//! The store's operations. A path is walked one real folder at a time, the way `cd -P` walks it:
//! the walk always stands in a real folder under the store root, and it only ever looks up
//! plain names in that folder. So nothing outside the store is read, changed or created.

use crate::contract::{parse_link, DocError, DocPath, Part};
use std::fs;
use std::io::{ErrorKind, Write};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

/// The most links one command may follow.
const MAX_LINKS: u32 = 8;

/// The real folders from the store root down to the current one. Never includes a link.
type Folder = Vec<String>;

fn missing_or_io(e: &std::io::Error) -> DocError {
    if e.kind() == ErrorKind::NotFound { DocError::Missing } else { DocError::Io }
}

/// One command's walk. `links` counts the links followed so far in this command.
struct Walk<'a> {
    root: &'a str,
    links: u32,
}

impl<'a> Walk<'a> {
    fn new(root: &'a str) -> Walk<'a> { Walk { root, links: 0 } }

    fn path(&self, at: &[String], name: &str) -> PathBuf {
        let mut p = PathBuf::from(self.root);
        p.extend(at);
        p.push(name);
        p
    }

    /// Count one link being followed, and return the parts of its text.
    fn follow(&mut self, p: &Path) -> Result<Vec<Part>, DocError> {
        self.links += 1;
        if self.links > MAX_LINKS { return Err(DocError::Refused); }
        let text = fs::read_link(p).map_err(|_| DocError::Io)?;
        let text = text.to_str().ok_or(DocError::Refused)?;
        parse_link(text)
    }

    /// Walk `parts` starting in the real folder `at`, and return the real folder reached.
    /// A missing name is created only when `create` is set.
    fn walk(&mut self, mut at: Folder, parts: &[Part], create: bool) -> Result<Folder, DocError> {
        for part in parts {
            at = match part {
                Part::Here => at,
                Part::Up => {
                    if at.pop().is_none() { return Err(DocError::Refused); }
                    at
                }
                Part::Name(name) => self.enter(at, name, create)?,
            };
        }
        Ok(at)
    }

    /// Enter the folder `name` inside `at`. A link is followed, and must lead to a folder.
    fn enter(&mut self, mut at: Folder, name: &str, create: bool) -> Result<Folder, DocError> {
        let p = self.path(&at, name);
        let st = match fs::symlink_metadata(&p) {
            Ok(st) => st,
            Err(e) if create && e.kind() == ErrorKind::NotFound => {
                fs::create_dir(&p).map_err(|_| DocError::Io)?;
                at.push(name.to_string());
                return Ok(at);
            }
            Err(e) => return Err(missing_or_io(&e)),
        };
        if st.file_type().is_symlink() {
            let parts = self.follow(&p)?;
            return self.walk(at, &parts, false);
        }
        if !st.is_dir() { return Err(DocError::Missing); }
        at.push(name.to_string());
        Ok(at)
    }
}

/// `get`: the text of the document at `raw`. Links are followed, the last one too.
pub fn get(root: &str, raw: &str) -> Result<String, DocError> {
    let path = DocPath::parse(raw)?;
    let mut w = Walk::new(root);
    let mut at = w.walk(Vec::new(), &path.dirs(), false)?;
    let mut name = path.leaf().to_string();
    loop {
        let p = w.path(&at, &name);
        let st = fs::symlink_metadata(&p).map_err(|e| missing_or_io(&e))?;
        if st.file_type().is_symlink() {
            let parts = w.follow(&p)?;
            let Some((last, init)) = parts.split_last() else { return Err(DocError::Refused) };
            at = w.walk(at, init, false)?;
            match last {
                Part::Name(n) => name = n.clone(),
                // The link ends at a folder, and a folder is not a document.
                Part::Here => return Err(DocError::Missing),
                Part::Up => {
                    if at.pop().is_none() { return Err(DocError::Refused); }
                    return Err(DocError::Missing);
                }
            }
        } else if st.is_dir() {
            return Err(DocError::Missing);
        } else if st.is_file() {
            return fs::read_to_string(&p).map_err(|_| DocError::Io);
        } else {
            return Err(DocError::Io);
        }
    }
}

/// `put`: save `text` and a newline as the document at `raw`, replacing an older document.
pub fn put(root: &str, raw: &str, text: &str) -> Result<(), DocError> {
    let path = DocPath::parse(raw)?;
    let mut w = Walk::new(root);
    let at = w.walk(Vec::new(), &path.dirs(), true)?;
    let p = w.path(&at, path.leaf());
    // A link or a folder already has the name. Only an older document is replaced.
    match fs::symlink_metadata(&p) {
        Ok(st) if !st.is_file() => return Err(DocError::Refused),
        Ok(_) => {}
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(_) => return Err(DocError::Io),
    }
    // Write beside the old file, then rename over it. A hard link elsewhere never sees the write.
    let tmp = w.path(&at, &format!(".put-{}", std::process::id()));
    write_new(&tmp, text)
        .and_then(|()| fs::rename(&tmp, &p))
        .map_err(|_| {
            let _ = fs::remove_file(&tmp);
            DocError::Io
        })
}

fn write_new(p: &Path, text: &str) -> std::io::Result<()> {
    let mut f = fs::OpenOptions::new().write(true).create_new(true).open(p)?;
    f.write_all(format!("{text}\n").as_bytes())
}

/// `link`: make `raw` a symlink whose text is `target`. The text is only checked when it is used.
pub fn link(root: &str, raw: &str, target: &str) -> Result<(), DocError> {
    let path = DocPath::parse(raw)?;
    if target.is_empty() || target.starts_with('/') || target.contains('\0') {
        return Err(DocError::Refused);
    }
    let mut w = Walk::new(root);
    let at = w.walk(Vec::new(), &path.dirs(), false)?;
    let p = w.path(&at, path.leaf());
    match fs::symlink_metadata(&p) {
        Ok(_) => Err(DocError::Refused),
        Err(e) if e.kind() == ErrorKind::NotFound => symlink(target, &p).map_err(|_| DocError::Io),
        Err(_) => Err(DocError::Io),
    }
}

/// `move`: rename the document, link or folder at `from` to `to`. Links on the way are followed,
/// but the last name of each path is taken as it is.
pub fn move_doc(root: &str, from_raw: &str, to_raw: &str) -> Result<(), DocError> {
    let from = DocPath::parse(from_raw)?;
    let to = DocPath::parse(to_raw)?;
    let mut w = Walk::new(root);
    let from_at = w.walk(Vec::new(), &from.dirs(), false)?;
    let from_p = w.path(&from_at, from.leaf());
    let from_st = fs::symlink_metadata(&from_p).map_err(|e| missing_or_io(&e))?;

    let to_at = w.walk(Vec::new(), &to.dirs(), false)?;
    let to_p = w.path(&to_at, to.leaf());
    match fs::symlink_metadata(&to_p) {
        Ok(_) => return Err(DocError::Refused),
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(_) => return Err(DocError::Io),
    }
    // A folder cannot move into itself.
    if from_st.is_dir() {
        let mut moved = from_at;
        moved.push(from.leaf().to_string());
        if to_at.starts_with(&moved) { return Err(DocError::Refused); }
    }
    fs::rename(&from_p, &to_p).map_err(|_| DocError::Io)
}
