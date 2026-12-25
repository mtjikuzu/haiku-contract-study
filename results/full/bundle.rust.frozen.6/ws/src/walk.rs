//! Walks paths through the store, following links as the README describes.
//!
//! The walk keeps the real folder names it has entered, so `..` is the folder that really holds
//! the current one (as with `cd -P`). Every path handed to the OS is built from those real names
//! and from entries checked with `symlink_metadata`, so no link is ever followed by the OS itself.

use crate::contract::{is_plain_name, DocError};
use std::collections::VecDeque;
use std::fs::{self, FileType};
use std::io::ErrorKind;

/// A path has at most this many names.
const MAX_NAMES: usize = 8;
/// One command follows at most this many links.
const MAX_LINKS: usize = 8;

/// What sits at a name. `Link` is only returned for a last name that was not followed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind { Missing, File, Dir, Link, Other }

/// The last name of a walked path: the real folder it is in (names from the store root), the name, and what it is.
#[derive(Debug)]
pub struct Loc { pub dir: Vec<String>, pub name: String, pub kind: Kind }

/// How a walk ended.
pub enum Found {
    Entry(Loc),
    /// The walk ended at a folder, reached through a link's `.` or `..`.
    Folder,
}

/// Split user text into 1 to 8 names that each follow the naming rules.
pub fn parse_path(s: &str) -> Result<Vec<String>, DocError> {
    let names: Vec<&str> = s.split('/').collect();
    if names.len() > MAX_NAMES || !names.iter().all(|n| is_plain_name(n)) {
        return Err(DocError::Refused);
    }
    Ok(names.iter().map(|n| n.to_string()).collect())
}

/// Take the entry a walk ended at. A walk that ended at a folder has no entry.
pub fn entry(found: Found) -> Result<Loc, DocError> {
    match found {
        Found::Entry(loc) => Ok(loc),
        Found::Folder => Err(DocError::Missing),
    }
}

/// The real path of a folder, given its real names from the store root.
pub fn folder_at(root: &str, dir: &[String]) -> String {
    let mut s = root.to_string();
    for d in dir {
        s.push('/');
        s.push_str(d);
    }
    s
}

/// The real path of the entry `loc` names.
pub fn at(root: &str, loc: &Loc) -> String {
    format!("{}/{}", folder_at(root, &loc.dir), loc.name)
}

fn kind_of(t: FileType) -> Kind {
    if t.is_symlink() {
        Kind::Link
    } else if t.is_dir() {
        Kind::Dir
    } else if t.is_file() {
        Kind::File
    } else {
        Kind::Other
    }
}

/// Walks paths from the store root. One walker serves one command, so its link count covers the whole command.
pub struct Walker<'a> {
    root: &'a str,
    links: usize,
}

impl<'a> Walker<'a> {
    pub fn new(root: &'a str) -> Self {
        Walker { root, links: 0 }
    }

    /// Walk `names` from the store root.
    ///
    /// `create` makes the folders the user named that are missing; folders named by a link never are.
    /// `follow_last` follows a link at the last name; links in the middle are always followed.
    pub fn walk(&mut self, names: &[String], create: bool, follow_last: bool) -> Result<Found, DocError> {
        // Each step is a name, and whether the user wrote it (rather than a link's text).
        let mut queue: VecDeque<(String, bool)> = names.iter().map(|n| (n.clone(), true)).collect();
        let mut stack: Vec<String> = Vec::new();
        while let Some((name, user)) = queue.pop_front() {
            let last = queue.is_empty();
            if name == "." || name == ".." {
                // Only link text has these. `..` leaving the store is refused, even if the path would come back in.
                if name == ".." && stack.pop().is_none() {
                    return Err(DocError::Refused);
                }
                if last {
                    return Ok(Found::Folder);
                }
                continue;
            }

            let full = format!("{}/{}", folder_at(self.root, &stack), name);
            let kind = match fs::symlink_metadata(&full) {
                Ok(m) => kind_of(m.file_type()),
                Err(e) if e.kind() == ErrorKind::NotFound => Kind::Missing,
                Err(_) => return Err(DocError::Io),
            };

            if kind == Kind::Link && (!last || !user || follow_last) {
                if self.links == MAX_LINKS {
                    return Err(DocError::Refused);
                }
                self.links += 1;
                let target = fs::read_link(&full).map_err(|_| DocError::Io)?;
                let text = target.to_str().ok_or(DocError::Refused)?;
                if text.is_empty() || text.starts_with('/') {
                    return Err(DocError::Refused);
                }
                let parts: Vec<&str> = text.split('/').collect();
                if !parts.iter().all(|p| *p == "." || *p == ".." || is_plain_name(p)) {
                    return Err(DocError::Refused);
                }
                for p in parts.iter().rev() {
                    queue.push_front((p.to_string(), false));
                }
                continue;
            }

            if last {
                // A link's text must lead to something; the user's own last name may be anything.
                if kind == Kind::Missing && !user {
                    return Err(DocError::Missing);
                }
                return Ok(Found::Entry(Loc { dir: stack, name, kind }));
            }

            match kind {
                Kind::Dir => stack.push(name),
                Kind::Missing if user && create => {
                    fs::create_dir(&full).map_err(|_| DocError::Io)?;
                    stack.push(name);
                }
                // Missing, or something that is not a folder, in the middle of a path.
                _ => return Err(DocError::Missing),
            }
        }
        Ok(Found::Folder)
    }
}
