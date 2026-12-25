//! The store's operations. Every path is walked one name at a time from the store root, and the walk
//! keeps the physical folder it is in (`folder`: names below the root, never a link). So `..` is the
//! real parent, as with `cd -P`, and a walk that would climb above the root is refused.

use crate::contract::{check_target, link_parts, parse_path, DocError, MAX_LINKS};
use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::symlink;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { File, Dir, Link, Other }

/// Where a walk ended.
pub enum Place {
    /// A name directly inside `folder`. `kind` is what sits there, or `None` for nothing.
    Name { folder: Vec<String>, name: String, kind: Option<Kind> },
    /// A folder itself, reached by `.` or `..` at the end.
    Folder(Vec<String>),
}

pub struct Store {
    root: PathBuf,
    links_left: u32,
}

fn kind_of(m: &fs::Metadata) -> Kind {
    let t = m.file_type();
    if t.is_symlink() { Kind::Link } else if t.is_dir() { Kind::Dir } else if t.is_file() { Kind::File } else { Kind::Other }
}

impl Store {
    /// A store for one command. Its link budget is shared by every walk the command makes.
    pub fn new(root: &str) -> Store {
        Store { root: PathBuf::from(root), links_left: MAX_LINKS }
    }

    /// The physical location of `name` inside `folder`.
    pub fn at(&self, folder: &[String], name: &str) -> PathBuf {
        let mut p = self.root.clone();
        for f in folder { p.push(f); }
        p.push(name);
        p
    }

    /// Walk `request` from the root. `follow_last`: a link at the very end is followed.
    /// `make`: folders named in the request that do not exist are created (links are never created through).
    pub fn walk(&mut self, request: &[String], follow_last: bool, make: bool) -> Result<Place, DocError> {
        // Each item: (name, whether it was typed in the request rather than read from a link's text).
        let mut queue: VecDeque<(String, bool)> = request.iter().map(|n| (n.clone(), true)).collect();
        let mut folder: Vec<String> = Vec::new();
        while let Some((part, asked)) = queue.pop_front() {
            let last = queue.is_empty();
            if part == "." {
                if last { return Ok(Place::Folder(folder)); }
                continue;
            }
            if part == ".." {
                if folder.pop().is_none() { return Err(DocError::Refused); } // would leave the store
                if last { return Ok(Place::Folder(folder)); }
                continue;
            }
            let here = self.at(&folder, &part);
            let kind = match fs::symlink_metadata(&here) {
                Ok(m) => Some(kind_of(&m)),
                Err(e) if e.kind() == ErrorKind::NotFound => None,
                Err(_) => return Err(DocError::Io),
            };
            match kind {
                Some(Kind::Link) if !last || follow_last => {
                    if self.links_left == 0 { return Err(DocError::Refused); }
                    self.links_left -= 1;
                    let text = fs::read_link(&here).map_err(|_| DocError::Io)?;
                    let text = text.to_str().ok_or(DocError::Refused)?;
                    for p in link_parts(text)?.into_iter().rev() {
                        queue.push_front((p, false));
                    }
                }
                Some(Kind::File) | Some(Kind::Other) if !last => return Err(DocError::Missing),
                Some(Kind::Dir) if !last => folder.push(part),
                None if !last => {
                    if !(make && asked) { return Err(DocError::Missing); }
                    fs::create_dir(&here).map_err(|_| DocError::Io)?;
                    folder.push(part);
                }
                _ => return Ok(Place::Name { folder, name: part, kind }),
            }
        }
        Ok(Place::Folder(folder))
    }
}

/// `get PATH`: the document's text, trimmed. Follows links anywhere in the path.
pub fn get(root: &str, raw: &str) -> Result<String, DocError> {
    let names = parse_path(raw)?;
    let mut store = Store::new(root);
    match store.walk(&names, true, false)? {
        Place::Name { folder, name, kind: Some(Kind::File) } => {
            fs::read_to_string(store.at(&folder, &name)).map_err(|_| DocError::Io)
        }
        Place::Name { kind: Some(Kind::Other), .. } => Err(DocError::Refused),
        _ => Err(DocError::Missing),
    }
}

/// `put PATH TEXT`: save TEXT and a newline as the document, replacing an older version.
pub fn put(root: &str, raw: &str, text: &str) -> Result<(), DocError> {
    let names = parse_path(raw)?;
    let mut store = Store::new(root);
    match store.walk(&names, false, true)? {
        Place::Name { folder, name, kind } => {
            let path = store.at(&folder, &name);
            let file = match kind {
                None => OpenOptions::new().write(true).create_new(true).open(&path),
                Some(Kind::File) => OpenOptions::new().write(true).truncate(true).open(&path),
                Some(_) => return Err(DocError::Refused), // a link, a folder or something else already has the name
            };
            let mut file = file.map_err(|_| DocError::Io)?;
            writeln!(file, "{text}").map_err(|_| DocError::Io)
        }
        Place::Folder(_) => Err(DocError::Refused),
    }
}

/// `link PATH TARGET`: make PATH a symlink whose text is TARGET. Creates no folders.
pub fn link(root: &str, raw: &str, target: &str) -> Result<(), DocError> {
    let names = parse_path(raw)?;
    check_target(target)?;
    let mut store = Store::new(root);
    match store.walk(&names, false, false)? {
        Place::Name { folder, name, kind: None } => {
            symlink(target, store.at(&folder, &name)).map_err(|_| DocError::Io)
        }
        _ => Err(DocError::Refused),
    }
}

/// `move FROM TO`: rename a document, a link or a folder. The last name of each is taken as it is.
pub fn mv(root: &str, from: &str, to: &str) -> Result<(), DocError> {
    let from_names = parse_path(from)?;
    let to_names = parse_path(to)?;
    let mut store = Store::new(root);
    let (from_folder, from_name, from_kind) = match store.walk(&from_names, false, false)? {
        Place::Name { folder, name, kind: Some(kind) } => (folder, name, kind),
        _ => return Err(DocError::Missing),
    };
    let (to_folder, to_name) = match store.walk(&to_names, false, false)? {
        Place::Name { folder, name, kind: None } => (folder, name),
        _ => return Err(DocError::Refused),
    };
    if from_kind == Kind::Dir {
        let mut moved = from_folder.clone();
        moved.push(from_name.clone());
        if to_folder.starts_with(&moved) { return Err(DocError::Refused); } // a folder moved into itself
    }
    fs::rename(store.at(&from_folder, &from_name), store.at(&to_folder, &to_name)).map_err(|_| DocError::Io)
}
