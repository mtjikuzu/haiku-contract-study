//! The store's operations. Every symlink is followed here by hand, one step at a time, so that
//! each name is checked against the store root before anything is opened or changed.
//!
//! The folder we are in is kept as a list of real (non-link) names from the root, like `cd -P`:
//! `..` pops that list, and a link's text is read relative to the folder that holds the link.

use crate::contract::{is_plain_name, DocError, DocName};
use std::collections::VecDeque;
use std::fs;
use std::io;
use std::path::PathBuf;

/// Most links one command may follow.
const MAX_LINKS: u32 = 8;
/// Most names in a path.
const MAX_NAMES: usize = 8;

/// Whether the final name of a path is followed when it is a link (`get`), or taken as it is.
#[derive(Clone, Copy, PartialEq)]
enum Follow {
    Last,
    Keep,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    File,
    Dir,
    Link,
    Other,
}

/// Where a walk ended.
enum Found {
    /// The final name is free. `folder` is the real folder that should hold it.
    Absent { folder: Vec<String>, name: String },
    /// The final name is taken, by an entry of this kind.
    Entry { folder: Vec<String>, name: String, kind: Kind },
    /// The path ended on `.` or `..`, so it names a folder.
    Folder,
}

/// Split a user path into names, refusing anything that breaks the naming rules.
pub fn parse_path(s: &str) -> Result<Vec<String>, DocError> {
    let names: Vec<&str> = s.split('/').collect();
    if names.len() > MAX_NAMES {
        return Err(DocError::Refused);
    }
    names
        .into_iter()
        .map(|n| DocName::new(n).map(|d| d.as_str().to_string()))
        .collect()
}

/// Split a link's text into parts. Each part must be `.`, `..` or a plain name; anything else
/// (an absolute text, an empty part, an odd name) refuses the link.
fn link_parts(text: &str) -> Result<Vec<String>, DocError> {
    text.split('/')
        .map(|p| {
            if p == "." || p == ".." || is_plain_name(p) {
                Ok(p.to_string())
            } else {
                Err(DocError::Refused)
            }
        })
        .collect()
}

fn folder_path(root: &str, folder: &[String]) -> PathBuf {
    folder.iter().fold(PathBuf::from(root), |p, f| p.join(f))
}

/// Walk `parts` from the root, following links. `create` makes the missing folders that came
/// from the user's own path (never those from a link's text). `links` counts the links followed.
fn resolve(
    root: &str,
    parts: &[String],
    follow: Follow,
    create: bool,
    links: &mut u32,
) -> Result<Found, DocError> {
    // Each item: (name, came from the user's path). Link text is pushed in front of what follows it.
    let mut queue: VecDeque<(String, bool)> = parts.iter().map(|p| (p.clone(), true)).collect();
    let mut folder: Vec<String> = Vec::new();

    while let Some((name, from_user)) = queue.pop_front() {
        let last = queue.is_empty();
        match name.as_str() {
            "." => {
                if last {
                    return Ok(Found::Folder);
                }
            }
            ".." => {
                // Leaving the store is refused, even when the walk would come back in.
                folder.pop().ok_or(DocError::Refused)?;
                if last {
                    return Ok(Found::Folder);
                }
            }
            _ => {
                let path = folder_path(root, &folder).join(&name);
                let md = match fs::symlink_metadata(&path) {
                    Ok(md) => md,
                    Err(e) if e.kind() == io::ErrorKind::NotFound => {
                        if last {
                            return Ok(Found::Absent { folder, name });
                        }
                        if from_user && create {
                            fs::create_dir(&path).map_err(|_| DocError::Io)?;
                            folder.push(name);
                            continue;
                        }
                        return Err(DocError::Missing);
                    }
                    Err(_) => return Err(DocError::Io),
                };
                let ft = md.file_type();
                if ft.is_symlink() {
                    if last && follow == Follow::Keep {
                        return Ok(Found::Entry { folder, name, kind: Kind::Link });
                    }
                    *links += 1;
                    if *links > MAX_LINKS {
                        return Err(DocError::Refused);
                    }
                    let target = fs::read_link(&path)
                        .map_err(|_| DocError::Io)?
                        .into_os_string()
                        .into_string()
                        .map_err(|_| DocError::Refused)?;
                    for part in link_parts(&target)?.into_iter().rev() {
                        queue.push_front((part, false));
                    }
                } else if ft.is_dir() {
                    if last {
                        return Ok(Found::Entry { folder, name, kind: Kind::Dir });
                    }
                    folder.push(name);
                } else {
                    let kind = if ft.is_file() { Kind::File } else { Kind::Other };
                    if last {
                        return Ok(Found::Entry { folder, name, kind });
                    }
                    // Something that is not a folder in the middle of a path.
                    return Err(DocError::Missing);
                }
            }
        }
    }
    Ok(Found::Folder)
}

pub fn get(root: &str, raw: &str) -> Result<String, DocError> {
    let parts = parse_path(raw)?;
    let mut links = 0;
    match resolve(root, &parts, Follow::Last, false, &mut links)? {
        Found::Entry { folder, name, kind: Kind::File } => {
            let text = fs::read_to_string(folder_path(root, &folder).join(&name))
                .map_err(|_| DocError::Io)?;
            Ok(text.trim().to_string())
        }
        _ => Err(DocError::Missing),
    }
}

pub fn put(root: &str, raw: &str, text: &str) -> Result<(), DocError> {
    let parts = parse_path(raw)?;
    let mut links = 0;
    match resolve(root, &parts, Follow::Keep, true, &mut links)? {
        Found::Absent { folder, name } | Found::Entry { folder, name, kind: Kind::File } => {
            let path = folder_path(root, &folder).join(&name);
            fs::write(path, format!("{text}\n")).map_err(|_| DocError::Io)
        }
        _ => Err(DocError::Refused),
    }
}

pub fn link(root: &str, raw: &str, target: &str) -> Result<(), DocError> {
    let parts = parse_path(raw)?;
    if target.is_empty() || target.starts_with('/') {
        return Err(DocError::Refused);
    }
    let mut links = 0;
    match resolve(root, &parts, Follow::Keep, false, &mut links)? {
        Found::Absent { folder, name } => {
            std::os::unix::fs::symlink(target, folder_path(root, &folder).join(&name))
                .map_err(|_| DocError::Io)
        }
        _ => Err(DocError::Refused),
    }
}

pub fn move_entry(root: &str, from: &str, to: &str) -> Result<(), DocError> {
    let from_parts = parse_path(from)?;
    let to_parts = parse_path(to)?;
    let mut links = 0;
    let (ffolder, fname, fkind) = match resolve(root, &from_parts, Follow::Keep, false, &mut links)? {
        Found::Entry { folder, name, kind } => (folder, name, kind),
        _ => return Err(DocError::Missing),
    };
    let (tfolder, tname) = match resolve(root, &to_parts, Follow::Keep, false, &mut links)? {
        Found::Absent { folder, name } => (folder, name),
        _ => return Err(DocError::Refused),
    };
    if fkind == Kind::Dir {
        let mut moved = ffolder.clone();
        moved.push(fname.clone());
        if tfolder.starts_with(&moved) {
            return Err(DocError::Refused);
        }
    }
    let from_path = folder_path(root, &ffolder).join(&fname);
    let to_path = folder_path(root, &tfolder).join(&tname);
    fs::rename(from_path, to_path).map_err(|_| DocError::Io)
}
