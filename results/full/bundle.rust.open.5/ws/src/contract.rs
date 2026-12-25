//! The contract of the document store: what a path is, and how one is walked.
//!
//! A walk only ever steps from the physical folder it is in, one plain name (or `.` / `..`) at a
//! time. The walk never hands a path to the operating system to resolve, so nothing can lead out
//! of the store except a `..` that the walk itself refuses at the root.

use std::fs::{self, Metadata};
use std::io::ErrorKind;
use std::os::unix::fs::symlink;

#[derive(Debug)]
pub enum DocError { Missing, Refused, Io }

/// Most names in one path.
pub const MAX_NAMES: usize = 8;
/// Most symlinks one command may follow.
pub const MAX_LINKS: usize = 8;

/// Letters, digits, `.`, `_` and `-` only, 1 to 64 bytes, and never starting with a dot.
pub fn is_plain_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && !s.starts_with('.')
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'_' || c == b'-')
}

/// A path from a customer: 1 to 8 plain names joined by `/`.
pub struct DocPath(Vec<String>);

impl DocPath {
    /// Turn untrusted text into a `DocPath`, or refuse it.
    pub fn parse(s: &str) -> Result<DocPath, DocError> {
        let names: Vec<&str> = s.split('/').collect();
        if names.len() > MAX_NAMES || !names.iter().all(|n| is_plain_name(n)) {
            return Err(DocError::Refused);
        }
        Ok(DocPath(names.into_iter().map(String::from).collect()))
    }

    /// Every name but the last: the folders the path goes through.
    fn parent(&self) -> &[String] { &self.0[..self.0.len() - 1] }

    /// The last name: the entry itself.
    fn last(&self) -> &str { &self.0[self.0.len() - 1] }
}

/// One part of a link's text.
enum Step { Here, Up, Name(String) }

/// Split a link's text into steps. A part that is not `.`, `..` or a plain name refuses the link.
fn parse_link(text: &str) -> Result<Vec<Step>, DocError> {
    text.split('/')
        .map(|p| match p {
            "." => Ok(Step::Here),
            ".." => Ok(Step::Up),
            _ if is_plain_name(p) => Ok(Step::Name(p.to_string())),
            _ => Err(DocError::Refused),
        })
        .collect()
}

/// What is at a name, without following it. `None` when nothing is there.
fn lookup(p: &str) -> Result<Option<Metadata>, DocError> {
    match fs::symlink_metadata(p) {
        Ok(m) => Ok(Some(m)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(_) => Err(DocError::Io),
    }
}

/// A walk through the store. `stack` is the physical folders from the root down to the folder
/// the walk is in; `links` counts the symlinks followed by the current command.
struct Walk<'a> {
    root: &'a str,
    stack: Vec<String>,
    links: usize,
}

impl<'a> Walk<'a> {
    fn new(root: &'a str) -> Walk<'a> {
        Walk { root, stack: Vec::new(), links: 0 }
    }

    /// The fs path of `name` inside the folder the walk is in.
    fn child(&self, name: &str) -> String {
        let mut p = self.root.to_string();
        for s in &self.stack {
            p.push('/');
            p.push_str(s);
        }
        p.push('/');
        p.push_str(name);
        p
    }

    /// Count one more followed link, refusing the ninth.
    fn take_link(&mut self) -> Result<(), DocError> {
        self.links += 1;
        if self.links > MAX_LINKS { Err(DocError::Refused) } else { Ok(()) }
    }

    /// The steps in the text of the symlink at `p`, all checked before any is used.
    fn read_link(p: &str) -> Result<Vec<Step>, DocError> {
        let text = fs::read_link(p)
            .map_err(|_| DocError::Io)?
            .into_os_string()
            .into_string()
            .map_err(|_| DocError::Refused)?;
        parse_link(&text)
    }

    /// Walk from the root through the folders named by `names`. Folders that are missing are
    /// created only when `create` is set and the name came from the path itself.
    fn enter_path(&mut self, names: &[String], create: bool) -> Result<(), DocError> {
        self.stack.clear();
        for n in names {
            self.enter(n, create)?;
        }
        Ok(())
    }

    /// Take one step from the folder the walk is in.
    fn step(&mut self, s: Step, create: bool) -> Result<(), DocError> {
        match s {
            Step::Here => Ok(()),
            Step::Up => self.stack.pop().map(|_| ()).ok_or(DocError::Refused),
            Step::Name(n) => self.enter(&n, create),
        }
    }

    /// Enter the folder `name` that sits inside the folder the walk is in, following links.
    fn enter(&mut self, name: &str, create: bool) -> Result<(), DocError> {
        let p = self.child(name);
        match lookup(&p)? {
            None if create => {
                fs::create_dir(&p).map_err(|_| DocError::Io)?;
                self.stack.push(name.to_string());
                Ok(())
            }
            None => Err(DocError::Missing),
            Some(m) if m.file_type().is_symlink() => {
                self.take_link()?;
                for s in Self::read_link(&p)? {
                    self.step(s, false)?;
                }
                Ok(())
            }
            Some(m) if m.is_dir() => {
                self.stack.push(name.to_string());
                Ok(())
            }
            Some(_) => Err(DocError::Missing),
        }
    }

    /// Find the document `name` inside the folder the walk is in, following links.
    /// Returns its fs path. Anything that is not a document is `Missing`.
    fn document(&mut self, name: &str) -> Result<String, DocError> {
        let p = self.child(name);
        match lookup(&p)? {
            None => Err(DocError::Missing),
            Some(m) if m.file_type().is_symlink() => {
                self.take_link()?;
                let mut steps = Self::read_link(&p)?;
                let last = steps.pop().ok_or(DocError::Refused)?;
                for s in steps {
                    self.step(s, false)?;
                }
                match last {
                    Step::Name(n) => self.document(&n),
                    other => {
                        // The link ends at a folder, which is not a document.
                        self.step(other, false)?;
                        Err(DocError::Missing)
                    }
                }
            }
            Some(m) if m.is_file() => Ok(p),
            Some(_) => Err(DocError::Missing),
        }
    }
}

/// Read the document at `path`.
pub fn read(root: &str, path: &DocPath) -> Result<String, DocError> {
    let mut w = Walk::new(root);
    w.enter_path(path.parent(), false)?;
    let file = w.document(path.last())?;
    fs::read_to_string(&file).map_err(|_| DocError::Io)
}

/// Save `text` and a newline as the document at `path`, creating folders on the way.
pub fn save(root: &str, path: &DocPath, text: &str) -> Result<(), DocError> {
    let mut w = Walk::new(root);
    w.enter_path(path.parent(), true)?;
    let p = w.child(path.last());
    match lookup(&p)? {
        None => {}
        Some(m) if m.is_file() => {}
        Some(_) => return Err(DocError::Refused),
    }
    fs::write(&p, format!("{text}\n")).map_err(|_| DocError::Io)
}

/// Make `path` a symlink holding `target`. Creates no folders.
pub fn link(root: &str, path: &DocPath, target: &str) -> Result<(), DocError> {
    if target.is_empty() || target.starts_with('/') {
        return Err(DocError::Refused);
    }
    let mut w = Walk::new(root);
    w.enter_path(path.parent(), false)?;
    let p = w.child(path.last());
    if lookup(&p)?.is_some() {
        return Err(DocError::Refused);
    }
    symlink(target, &p).map_err(|_| DocError::Io)
}

/// Rename the entry at `from` to `to`. Links are moved as links; creates no folders.
pub fn move_to(root: &str, from: &DocPath, to: &DocPath) -> Result<(), DocError> {
    let mut w = Walk::new(root);
    w.enter_path(from.parent(), false)?;
    let from_dir = w.stack.clone();
    let from_p = w.child(from.last());
    let from_meta = lookup(&from_p)?.ok_or(DocError::Missing)?;

    w.enter_path(to.parent(), false)?;
    let to_p = w.child(to.last());
    if lookup(&to_p)?.is_some() {
        return Err(DocError::Refused);
    }
    if from_meta.is_dir() {
        let mut moved = from_dir;
        moved.push(from.last().to_string());
        if w.stack.starts_with(&moved) {
            return Err(DocError::Refused);
        }
    }
    fs::rename(&from_p, &to_p).map_err(|_| DocError::Io)
}
