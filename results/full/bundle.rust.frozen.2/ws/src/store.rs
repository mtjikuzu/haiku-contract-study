//! Paths in the store: what a path may look like, how links are followed, and the operations
//! that use them. The walk only ever stands on real folders. A link is followed by reading its
//! text here, one part at a time, so nothing outside the store is touched.

use crate::contract::{DocError, DocName};
use std::collections::VecDeque;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

/// Most names in one customer path.
const MAX_NAMES: usize = 8;
/// Most links one command may follow.
const MAX_LINKS: u32 = 8;

/// A customer path: 1 to 8 names that each follow the naming rules.
fn parse_path(s: &str) -> Result<Vec<String>, DocError> {
    if s.split('/').count() > MAX_NAMES {
        return Err(DocError::Refused);
    }
    s.split('/')
        .map(|part| DocName::new(part).map(|n| n.as_str().to_string()))
        .collect()
}

/// One step still to take: a name from the customer's path, or a part of a link's text.
struct Step {
    name: String,
    from_path: bool,
}

fn link_part(part: &str) -> Result<Step, DocError> {
    let name = match part {
        "." | ".." => part.to_string(),
        _ => DocName::new(part)?.as_str().to_string(),
    };
    Ok(Step { name, from_path: false })
}

/// Split link text into steps. The whole text is checked before any of it is used.
fn link_steps(text: &str) -> Result<Vec<Step>, DocError> {
    text.split('/').map(link_part).collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Missing,
    Dir,
    File,
    Link,
    Other,
}

/// Where a walk ended: the real folder that holds the last entry, and that entry's name.
/// `name` is `None` only when the walk ended on a folder through `.` or `..`.
struct Found {
    parent: Vec<String>,
    name: Option<String>,
    kind: Kind,
}

struct Store<'a> {
    root: &'a str,
    links: u32,
}

impl Store<'_> {
    /// The real path of `name` inside the real folder `folders`.
    fn at(&self, folders: &[String], name: Option<&str>) -> PathBuf {
        let mut p = PathBuf::from(self.root);
        for f in folders {
            p.push(f);
        }
        if let Some(n) = name {
            p.push(n);
        }
        p
    }

    fn file_path(&self, f: &Found) -> PathBuf {
        self.at(&f.parent, f.name.as_deref())
    }

    /// Walk `path` from the store root.
    ///
    /// Every name before the last is taken as a folder, following links. With `create`, a
    /// missing name from the customer's own path is made into a folder. The last name is
    /// followed only when `follow_last` is set. A walk that needs more than `MAX_LINKS`
    /// links is refused.
    fn walk(&mut self, path: &[String], follow_last: bool, create: bool) -> Result<Found, DocError> {
        let mut here: Vec<String> = Vec::new();
        let mut todo: VecDeque<Step> = path
            .iter()
            .map(|n| Step { name: n.clone(), from_path: true })
            .collect();

        while let Some(step) = todo.pop_front() {
            let last = todo.is_empty();
            let name = step.name;

            if name == "." || name == ".." {
                // `..` is the real parent. At the store root it would leave the store.
                if name == ".." && here.pop().is_none() {
                    return Err(DocError::Refused);
                }
                if last {
                    return Ok(Found { parent: here, name: None, kind: Kind::Dir });
                }
                continue;
            }

            let full = self.at(&here, Some(name.as_str()));
            let st = match fs::symlink_metadata(&full) {
                Ok(st) => st,
                Err(e) if e.kind() == ErrorKind::NotFound => {
                    if last {
                        return Ok(Found { parent: here, name: Some(name), kind: Kind::Missing });
                    }
                    if step.from_path && create {
                        fs::create_dir(&full).map_err(|_| DocError::Io)?;
                        here.push(name);
                        continue;
                    }
                    return Err(DocError::Missing);
                }
                Err(_) => return Err(DocError::Io),
            };

            if st.file_type().is_symlink() {
                if last && !follow_last {
                    return Ok(Found { parent: here, name: Some(name), kind: Kind::Link });
                }
                self.links += 1;
                if self.links > MAX_LINKS {
                    return Err(DocError::Refused);
                }
                let target = fs::read_link(&full).map_err(|_| DocError::Io)?;
                let target = target.to_str().ok_or(DocError::Refused)?;
                // The link's text is relative to the folder that holds the link, which is `here`.
                for s in link_steps(target)?.into_iter().rev() {
                    todo.push_front(s);
                }
                continue;
            }

            if st.is_dir() {
                if last {
                    return Ok(Found { parent: here, name: Some(name), kind: Kind::Dir });
                }
                here.push(name);
                continue;
            }

            let kind = if st.is_file() { Kind::File } else { Kind::Other };
            if last {
                return Ok(Found { parent: here, name: Some(name), kind });
            }
            // Something that is not a folder sits in the middle of the path.
            return Err(DocError::Missing);
        }

        Ok(Found { parent: here, name: None, kind: Kind::Dir })
    }
}

/// `get PATH`: the document's text. Links are followed, and a folder is missing.
pub fn get(root: &str, path: &str) -> Result<String, DocError> {
    let names = parse_path(path)?;
    let mut store = Store { root, links: 0 };
    let f = store.walk(&names, true, false)?;
    match f.kind {
        Kind::File => fs::read_to_string(store.file_path(&f)).map_err(|_| DocError::Io),
        Kind::Other => Err(DocError::Refused),
        _ => Err(DocError::Missing),
    }
}

/// `put PATH TEXT`: save TEXT and a newline as the document at PATH.
pub fn put(root: &str, path: &str, text: &str) -> Result<(), DocError> {
    let names = parse_path(path)?;
    let mut store = Store { root, links: 0 };
    let f = store.walk(&names, false, true)?;
    match f.kind {
        Kind::Missing | Kind::File => {
            fs::write(store.file_path(&f), format!("{text}\n")).map_err(|_| DocError::Io)
        }
        _ => Err(DocError::Refused),
    }
}

/// `link PATH TARGET`: make PATH a symlink whose text is TARGET.
pub fn link(root: &str, path: &str, target: &str) -> Result<(), DocError> {
    let names = parse_path(path)?;
    if target.is_empty() || target.starts_with('/') || target.contains('\0') {
        return Err(DocError::Refused);
    }
    let mut store = Store { root, links: 0 };
    let f = store.walk(&names, false, false)?;
    if f.kind != Kind::Missing {
        return Err(DocError::Refused);
    }
    symlink(target, store.file_path(&f)).map_err(|_| DocError::Io)
}

/// `move FROM TO`: rename a document, a link or a folder.
pub fn move_doc(root: &str, from: &str, to: &str) -> Result<(), DocError> {
    let from_names = parse_path(from)?;
    let to_names = parse_path(to)?;
    let mut store = Store { root, links: 0 };

    let src = store.walk(&from_names, false, false)?;
    let src_name = match (&src.name, src.kind) {
        (Some(n), k) if k != Kind::Missing => n.clone(),
        _ => return Err(DocError::Missing),
    };

    let dst = store.walk(&to_names, false, false)?;
    let dst_name = match (&dst.name, dst.kind) {
        (Some(n), Kind::Missing) => n.clone(),
        _ => return Err(DocError::Refused),
    };

    if src.kind == Kind::Dir {
        let mut src_dir = src.parent.clone();
        src_dir.push(src_name.clone());
        if dst.parent.starts_with(&src_dir) {
            return Err(DocError::Refused);
        }
    }

    let from_path = store.at(&src.parent, Some(&src_name));
    let to_path = store.at(&dst.parent, Some(&dst_name));
    fs::rename(from_path, to_path).map_err(|_| DocError::Io)
}
