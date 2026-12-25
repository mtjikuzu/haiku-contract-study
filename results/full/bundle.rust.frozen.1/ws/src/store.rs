//! The store's operations on paths. Links are followed here by hand: every folder the walk enters is a
//! real folder under the canonical store root, so the operating system never follows a link for us.

use crate::contract::{is_plain_name, DocError};
use std::collections::VecDeque;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

/// Links one command may follow.
const MAX_FOLLOWS: u32 = 8;
/// Names in one path.
const MAX_PARTS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    File,
    Dir,
    Link,
    Other,
}

enum Found {
    /// The path ends at this folder (only reachable through a `.` or `..` in a link's text).
    Folder(Vec<String>),
    /// The path ends at `name` inside the real folder `dir`. `kind` is `None` when nothing is there.
    Entry { dir: Vec<String>, name: String, kind: Option<Kind> },
}

/// A path is 1 to 8 plain names joined by `/`.
fn parse_path(raw: &str) -> Result<Vec<String>, DocError> {
    let parts: Vec<&str> = raw.split('/').collect();
    if parts.len() > MAX_PARTS || !parts.iter().all(|p| is_plain_name(p)) {
        return Err(DocError::Refused);
    }
    Ok(parts.into_iter().map(String::from).collect())
}

/// Turn an error from looking at the file system into a reply.
fn fs_error(e: &std::io::Error) -> DocError {
    if e.kind() == ErrorKind::NotFound { DocError::Missing } else { DocError::Io }
}

/// One command's view of the store: the canonical root, and how many links it has followed.
struct Store {
    root: PathBuf,
    follows: u32,
}

impl Store {
    fn open(root: &str) -> Result<Store, DocError> {
        let root = fs::canonicalize(root).map_err(|e| fs_error(&e))?;
        if !root.is_dir() {
            return Err(DocError::Missing);
        }
        Ok(Store { root, follows: 0 })
    }

    fn real_path(&self, dir: &[String]) -> PathBuf {
        dir.iter().fold(self.root.clone(), |p, n| p.join(n))
    }

    /// Walk `parts` from the store root.
    ///
    /// Each name of the path must be a folder, or a link to one, except the last. A folder named by the
    /// path that does not exist is created when `create` is set. A link's text is checked as a whole
    /// before any of it is used, and a missing name in it is `Missing`. The last name is followed only
    /// when `follow_last` is set.
    fn walk(&mut self, parts: &[String], follow_last: bool, create: bool) -> Result<Found, DocError> {
        let mut stack: Vec<String> = Vec::new();
        // The bool says whether the name came from the command's path (true) or from a link's text.
        let mut queue: VecDeque<(String, bool)> = parts.iter().map(|p| (p.clone(), true)).collect();

        while let Some((name, from_path)) = queue.pop_front() {
            let last = queue.is_empty();

            if name == "." {
                if last {
                    return Ok(Found::Folder(stack));
                }
                continue;
            }
            if name == ".." {
                // `..` is the folder that really holds this one. Above the store is refused.
                if stack.pop().is_none() {
                    return Err(DocError::Refused);
                }
                if last {
                    return Ok(Found::Folder(stack));
                }
                continue;
            }

            let path = self.real_path(&stack).join(&name);
            let meta = match fs::symlink_metadata(&path) {
                Ok(m) => m,
                Err(e) if e.kind() == ErrorKind::NotFound => {
                    if last {
                        return Ok(Found::Entry { dir: stack, name, kind: None });
                    }
                    if from_path && create {
                        fs::create_dir(&path).map_err(|_| DocError::Io)?;
                        stack.push(name);
                        continue;
                    }
                    return Err(DocError::Missing);
                }
                Err(_) => return Err(DocError::Io),
            };

            if meta.file_type().is_symlink() {
                if last && !follow_last {
                    return Ok(Found::Entry { dir: stack, name, kind: Some(Kind::Link) });
                }
                self.follows += 1;
                if self.follows > MAX_FOLLOWS {
                    return Err(DocError::Refused);
                }
                let text = fs::read_link(&path)
                    .map_err(|_| DocError::Io)?
                    .into_os_string()
                    .into_string()
                    .map_err(|_| DocError::Refused)?;
                // The text is relative to the folder that holds the link, which is `stack` now.
                let parts: Vec<&str> = text.split('/').collect();
                if !parts.iter().all(|p| *p == "." || *p == ".." || is_plain_name(p)) {
                    return Err(DocError::Refused);
                }
                for p in parts.into_iter().rev() {
                    queue.push_front((p.to_string(), false));
                }
                continue;
            }

            if meta.is_dir() {
                if last {
                    return Ok(Found::Entry { dir: stack, name, kind: Some(Kind::Dir) });
                }
                stack.push(name);
                continue;
            }

            let kind = if meta.is_file() { Kind::File } else { Kind::Other };
            if last {
                return Ok(Found::Entry { dir: stack, name, kind: Some(kind) });
            }
            // Something that is not a folder in the middle of a path.
            return Err(DocError::Missing);
        }

        Ok(Found::Folder(stack))
    }
}

pub fn get(root: &str, path: &str) -> Result<String, DocError> {
    let parts = parse_path(path)?;
    let mut store = Store::open(root)?;
    match store.walk(&parts, true, false)? {
        Found::Entry { dir, name, kind: Some(Kind::File) } => {
            let file = store.real_path(&dir).join(name);
            fs::read_to_string(file).map_err(|_| DocError::Io)
        }
        Found::Entry { kind: Some(Kind::Other), .. } => Err(DocError::Io),
        _ => Err(DocError::Missing),
    }
}

pub fn put(root: &str, path: &str, text: &str) -> Result<(), DocError> {
    let parts = parse_path(path)?;
    let mut store = Store::open(root)?;
    match store.walk(&parts, false, true)? {
        Found::Entry { dir, name, kind: None | Some(Kind::File) } => {
            let file = store.real_path(&dir).join(name);
            fs::write(file, format!("{text}\n")).map_err(|_| DocError::Io)
        }
        Found::Entry { kind: Some(Kind::Other), .. } => Err(DocError::Io),
        Found::Entry { kind: Some(Kind::Link | Kind::Dir), .. } | Found::Folder(_) => Err(DocError::Refused),
    }
}

pub fn link(root: &str, path: &str, target: &str) -> Result<(), DocError> {
    let parts = parse_path(path)?;
    if target.is_empty() || target.starts_with('/') {
        return Err(DocError::Refused);
    }
    let mut store = Store::open(root)?;
    match store.walk(&parts, false, false)? {
        Found::Entry { dir, name, kind: None } => {
            let at = store.real_path(&dir).join(name);
            std::os::unix::fs::symlink(target, at).map_err(|_| DocError::Io)
        }
        _ => Err(DocError::Refused),
    }
}

pub fn move_entry(root: &str, from: &str, to: &str) -> Result<(), DocError> {
    let from_parts = parse_path(from)?;
    let to_parts = parse_path(to)?;
    let mut store = Store::open(root)?;

    // FROM is looked at first.
    let (from_dir, from_name, from_kind) = match store.walk(&from_parts, false, false)? {
        Found::Entry { dir, name, kind: Some(kind) } => (dir, name, kind),
        _ => return Err(DocError::Missing),
    };
    let (to_dir, to_name) = match store.walk(&to_parts, false, false)? {
        Found::Entry { dir, name, kind: None } => (dir, name),
        _ => return Err(DocError::Refused),
    };

    if from_kind == Kind::Dir {
        let mut moved: Vec<String> = from_dir.clone();
        moved.push(from_name.clone());
        if to_dir.starts_with(&moved) {
            return Err(DocError::Refused);
        }
    }

    let from_path = store.real_path(&from_dir).join(&from_name);
    let to_path = store.real_path(&to_dir).join(&to_name);
    fs::rename(from_path, to_path).map_err(|_| DocError::Io)
}
