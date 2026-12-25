//! Operations on the store folder. Every path is walked one name at a time from the root, so that
//! `..` means the folder that physically holds the current one (as `cd -P`) and nothing is ever
//! resolved by the operating system through a link. The walk never leaves the root.

use crate::contract::{check_target, link_parts, DocError};
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

/// The most links one command may follow.
const MAX_LINKS: u32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { File, Dir, Link, Other }

/// The physical path of `name` inside the folder `dir` (names from the root).
fn phys(root: &str, dir: &[String], name: &str) -> PathBuf {
    let mut p = PathBuf::from(root);
    p.extend(dir);
    p.push(name);
    p
}

pub struct Walk<'a> {
    root: &'a str,
    /// The physical folder now being looked in, as names from the root. It never contains a link.
    dir: Vec<String>,
    /// Links followed so far in this command.
    links: u32,
}

impl<'a> Walk<'a> {
    pub fn new(root: &'a str) -> Self {
        Walk { root, dir: Vec::new(), links: 0 }
    }

    /// Go back to the root folder. The link count carries on.
    pub fn to_root(&mut self) {
        self.dir.clear();
    }

    pub fn dir(&self) -> &[String] {
        &self.dir
    }

    fn path_of(&self, name: &str) -> PathBuf {
        phys(self.root, &self.dir, name)
    }

    /// What `name` is in the current folder. A link is reported as a link, not followed.
    pub fn kind(&self, name: &str) -> Result<Option<Kind>, DocError> {
        match fs::symlink_metadata(self.path_of(name)) {
            Ok(m) => {
                let t = m.file_type();
                Ok(Some(if t.is_symlink() {
                    Kind::Link
                } else if t.is_dir() {
                    Kind::Dir
                } else if t.is_file() {
                    Kind::File
                } else {
                    Kind::Other
                }))
            }
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(_) => Err(DocError::Io),
        }
    }

    /// Read the text of the link `name` in the current folder, counting it against the limit.
    fn link_text(&mut self, name: &str) -> Result<Vec<String>, DocError> {
        self.links += 1;
        if self.links > MAX_LINKS {
            return Err(DocError::Refused);
        }
        let text = fs::read_link(self.path_of(name)).map_err(|_| DocError::Io)?;
        let text = text.to_str().ok_or(DocError::Refused)?;
        link_parts(text)
    }

    /// Move one step into `part`, which must be a folder. `create` makes a missing folder; it is
    /// only set for the names the caller typed, never for names found in a link's text.
    pub fn step(&mut self, part: &str, create: bool) -> Result<(), DocError> {
        match part {
            "." => Ok(()),
            ".." => self.dir.pop().map(|_| ()).ok_or(DocError::Refused),
            name => match self.kind(name)? {
                Some(Kind::Dir) => {
                    self.dir.push(name.to_string());
                    Ok(())
                }
                Some(Kind::Link) => {
                    // Every part of the link's text must lead to a folder.
                    for p in self.link_text(name)? {
                        self.step(&p, false)?;
                    }
                    Ok(())
                }
                Some(_) => Err(DocError::Missing),
                None if create => {
                    fs::create_dir(self.path_of(name)).map_err(|_| DocError::Io)?;
                    self.dir.push(name.to_string());
                    Ok(())
                }
                None => Err(DocError::Missing),
            },
        }
    }

    /// Read the document `name` in the current folder, following links at the end as well.
    pub fn read_final(&mut self, name: &str) -> Result<String, DocError> {
        match self.kind(name)? {
            None | Some(Kind::Dir) => Err(DocError::Missing),
            Some(Kind::Other) => Err(DocError::Refused),
            Some(Kind::File) => fs::read_to_string(self.path_of(name)).map_err(|_| DocError::Io),
            Some(Kind::Link) => {
                let parts = self.link_text(name)?;
                let Some((last, middle)) = parts.split_last() else { return Err(DocError::Refused) };
                for p in middle {
                    self.step(p, false)?;
                }
                match last.as_str() {
                    // The link ends at a folder, which is never a document.
                    "." | ".." => {
                        self.step(last, false)?;
                        Err(DocError::Missing)
                    }
                    _ => self.read_final(last),
                }
            }
        }
    }
}

/// Split a path into the names that lead to its folder and its last name.
fn split(path: &[String]) -> (&String, &[String]) {
    let (last, middle) = path.split_last().expect("a parsed path has at least one name");
    (last, middle)
}

pub fn get(root: &str, path: &[String]) -> Result<String, DocError> {
    let (last, middle) = split(path);
    let mut w = Walk::new(root);
    for p in middle {
        w.step(p, false)?;
    }
    w.read_final(last)
}

pub fn put(root: &str, path: &[String], text: &str) -> Result<(), DocError> {
    let (last, middle) = split(path);
    let mut w = Walk::new(root);
    for p in middle {
        w.step(p, true)?;
    }
    match w.kind(last)? {
        None | Some(Kind::File) => {}
        Some(_) => return Err(DocError::Refused),
    }
    fs::write(w.path_of(last), format!("{text}\n")).map_err(|_| DocError::Io)
}

pub fn link(root: &str, path: &[String], target: &str) -> Result<(), DocError> {
    check_target(target)?;
    let (last, middle) = split(path);
    let mut w = Walk::new(root);
    for p in middle {
        w.step(p, false)?;
    }
    if w.kind(last)?.is_some() {
        return Err(DocError::Refused);
    }
    symlink(target, w.path_of(last)).map_err(|_| DocError::Io)
}

pub fn move_entry(root: &str, from: &[String], to: &[String]) -> Result<(), DocError> {
    let (from_last, from_middle) = split(from);
    let (to_last, to_middle) = split(to);
    let mut w = Walk::new(root);

    // FROM is looked at first. Its last name is taken as it is, so a link moves itself.
    for p in from_middle {
        w.step(p, false)?;
    }
    let from_kind = w.kind(from_last)?.ok_or(DocError::Missing)?;
    let from_dir = w.dir().to_vec();
    let from_src = w.path_of(from_last);

    w.to_root();
    for p in to_middle {
        w.step(p, false)?;
    }
    if w.kind(to_last)?.is_some() {
        return Err(DocError::Refused);
    }
    if from_kind == Kind::Dir {
        let mut moved = from_dir.clone();
        moved.push(from_last.clone());
        if w.dir().starts_with(&moved) {
            return Err(DocError::Refused);
        }
    }
    fs::rename(from_src, w.path_of(to_last)).map_err(|_| DocError::Io)
}
