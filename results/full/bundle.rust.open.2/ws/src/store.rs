//! The store's folders and links. A walk finds where a path leads, following links the way
//! `cd -P` would, and the operations (get, put, link, rename) are built on that walk.

use crate::contract::{parse_link, DocError};
use std::collections::VecDeque;
use std::fs;
use std::io::{ErrorKind, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

/// How many links one command may follow.
const MAX_LINKS: u32 = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    File,
    Dir,
    Other,
}

/// A folder, as the names that lead to it from the store's root. Only real folders are ever
/// pushed here, so joining these names never passes through a link.
type Folder = Vec<String>;

/// The result of a walk.
enum Found {
    /// The store's root, or a folder reached through a link's `.` or `..`.
    Folder(Folder),
    /// Nothing is at `name` inside `dir`.
    Nothing { dir: Folder, name: String },
    /// A file, a folder or something else. It is not a link.
    Entry { dir: Folder, name: String, kind: Kind },
    /// A link that the walk did not follow, because it was the last name and the caller
    /// asked for that.
    Link { dir: Folder, name: String },
}

/// One command's view of the store. Its link budget starts full.
pub struct Store {
    root: PathBuf,
    links: u32,
}

impl Store {
    pub fn new(root: &str) -> Store {
        Store { root: PathBuf::from(root), links: 0 }
    }

    fn path_in(&self, dir: &[String]) -> PathBuf {
        let mut p = self.root.clone();
        p.extend(dir);
        p
    }

    /// Find where the last of `names` lives. Every other name must be a folder, and links are
    /// followed to reach them. With `create`, folders named by the caller that do not exist are
    /// made. Names that come from a link's text must already exist. The last name is followed
    /// only when `follow_last` is set.
    fn walk(&mut self, names: &[String], create: bool, follow_last: bool) -> Result<Found, DocError> {
        let mut dir: Folder = Vec::new();
        // Each pending name, and whether the caller named it (as opposed to a link's text).
        let mut queue: VecDeque<(String, bool)> = names.iter().map(|n| (n.clone(), true)).collect();
        while let Some((name, from_caller)) = queue.pop_front() {
            let last = queue.is_empty();
            if name == "." {
                continue;
            }
            if name == ".." {
                // Going up from the store's root would leave the store.
                dir.pop().ok_or(DocError::Refused)?;
                continue;
            }
            let path = self.path_in(&dir).join(&name);
            let meta = match fs::symlink_metadata(&path) {
                Ok(m) => m,
                Err(e) if e.kind() == ErrorKind::NotFound => {
                    if last {
                        return Ok(Found::Nothing { dir, name });
                    }
                    if !(from_caller && create) {
                        return Err(DocError::Missing);
                    }
                    fs::create_dir(&path).map_err(|_| DocError::Io)?;
                    dir.push(name);
                    continue;
                }
                Err(_) => return Err(DocError::Io),
            };
            if meta.file_type().is_symlink() {
                if last && !follow_last {
                    return Ok(Found::Link { dir, name });
                }
                self.links += 1;
                if self.links > MAX_LINKS {
                    return Err(DocError::Refused);
                }
                let text = fs::read_link(&path).map_err(|_| DocError::Io)?;
                // The link's parts go in front of the names still pending, so they are
                // resolved from the folder that holds the link.
                for part in parse_link(text.as_os_str().as_bytes())?.into_iter().rev() {
                    queue.push_front((part, false));
                }
                continue;
            }
            let kind = if meta.is_file() {
                Kind::File
            } else if meta.is_dir() {
                Kind::Dir
            } else {
                Kind::Other
            };
            if last {
                return Ok(Found::Entry { dir, name, kind });
            }
            if kind != Kind::Dir {
                return Err(DocError::Missing);
            }
            dir.push(name);
        }
        Ok(Found::Folder(dir))
    }

    /// The text of a document. Links are followed. A folder, or anything that is not a file, is missing.
    pub fn get(&mut self, names: &[String]) -> Result<String, DocError> {
        match self.walk(names, false, true)? {
            Found::Entry { dir, name, kind: Kind::File } => {
                fs::read_to_string(self.path_in(&dir).join(name)).map_err(|_| DocError::Io)
            }
            _ => Err(DocError::Missing),
        }
    }

    /// Save `text` and a newline as the document. Missing folders named by the caller are made.
    pub fn put(&mut self, names: &[String], text: &str) -> Result<(), DocError> {
        let (dir, name) = match self.walk(names, true, false)? {
            Found::Nothing { dir, name } | Found::Entry { dir, name, kind: Kind::File } => (dir, name),
            _ => return Err(DocError::Refused),
        };
        let folder = self.path_in(&dir);
        // Write a new file and rename it over the old one, so no other inode is ever modified.
        let tmp = folder.join(format!(".put-{}.tmp", std::process::id()));
        if write_then_rename(&tmp, text, &folder.join(&name)).is_err() {
            let _ = fs::remove_file(&tmp);
            return Err(DocError::Io);
        }
        Ok(())
    }

    /// Make `names` a symlink whose text is `target`. No folders are made.
    pub fn link(&mut self, names: &[String], target: &str) -> Result<(), DocError> {
        if target.is_empty() || target.starts_with('/') {
            return Err(DocError::Refused);
        }
        match self.walk(names, false, false)? {
            Found::Nothing { dir, name } => {
                symlink(target, self.path_in(&dir).join(name)).map_err(|_| DocError::Io)
            }
            _ => Err(DocError::Refused),
        }
    }

    /// Rename a document, a link or a folder. The last name of each path is taken as it is.
    pub fn rename_entry(&mut self, from: &[String], to: &[String]) -> Result<(), DocError> {
        let (from_dir, from_name, from_is_dir) = match self.walk(from, false, false)? {
            Found::Entry { dir, name, kind } => (dir, name, kind == Kind::Dir),
            Found::Link { dir, name } => (dir, name, false),
            _ => return Err(DocError::Missing),
        };
        let (to_dir, to_name) = match self.walk(to, false, false)? {
            Found::Nothing { dir, name } => (dir, name),
            _ => return Err(DocError::Refused),
        };
        if from_is_dir {
            let mut moved = from_dir.clone();
            moved.push(from_name.clone());
            if to_dir.starts_with(&moved) {
                return Err(DocError::Refused);
            }
        }
        let src = self.path_in(&from_dir).join(&from_name);
        let dst = self.path_in(&to_dir).join(&to_name);
        fs::rename(src, dst).map_err(|_| DocError::Io)
    }
}

fn write_then_rename(tmp: &Path, text: &str, dest: &Path) -> std::io::Result<()> {
    // `create_new` refuses to open anything that is already there, links included.
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(tmp)?;
    file.write_all(text.as_bytes())?;
    file.write_all(b"\n")?;
    drop(file);
    fs::rename(tmp, dest)
}
