//! Walking a path through the store. Folders and links are followed here, one name at a time,
//! so that the operating system never follows a link on its own: every link is read, checked
//! and expanded by this code, and the walk never leaves the store.
use crate::contract::{is_plain_name, DocError, DocName};
use std::collections::VecDeque;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// The most links one command may follow.
const MAX_LINKS: u32 = 8;

/// The most names a path may have.
const MAX_NAMES: usize = 8;

/// Split a path into its names: 1 to 8 names, each one following the naming rules.
pub fn parse_path(s: &str) -> Result<Vec<String>, DocError> {
    let parts: Vec<&str> = s.split('/').collect();
    if parts.len() > MAX_NAMES {
        return Err(DocError::Refused);
    }
    parts
        .iter()
        .map(|p| DocName::new(*p).map(|d| d.as_str().to_string()))
        .collect()
}

/// What the last name of a path means.
#[derive(Clone, Copy)]
pub enum Tail {
    /// Every name is a folder.
    Folder,
    /// The last name is followed through links, as `get` does.
    Follow,
    /// The last name is taken as it is, even when it is a link.
    Keep,
}

/// One pending step of a walk.
enum Step {
    /// `..`: the folder that really holds the current one.
    Up,
    /// A name. `asked` means it came from the command's own path (so it may be created),
    /// and `leaf` means it is the last name of the whole walk.
    Name { name: String, asked: bool, leaf: bool },
}

/// A walk over the store, for one command. The link budget is shared by all walks of a command.
pub struct Walk {
    root: PathBuf,
    links_left: u32,
}

impl Walk {
    pub fn new(root: &str) -> Walk {
        Walk { root: PathBuf::from(root), links_left: MAX_LINKS }
    }

    /// The real path of the folder or entry at `comps`, which counts from the store folder.
    pub fn full(&self, comps: &[String]) -> PathBuf {
        let mut p = self.root.clone();
        p.extend(comps);
        p
    }

    /// Walk `names` from the store folder and return the names, from the store folder, of the
    /// place reached. With `Tail::Folder` every name must be a folder, and with `create` set the
    /// folders named in the command that are missing are made. With `Tail::Follow` or
    /// `Tail::Keep` the last name is the entry itself, which may be missing; the caller decides.
    pub fn locate(&mut self, names: &[String], tail: Tail, create: bool) -> Result<Vec<String>, DocError> {
        let n = names.len();
        let mut queue: VecDeque<Step> = names
            .iter()
            .enumerate()
            .map(|(i, name)| Step::Name {
                name: name.clone(),
                asked: true,
                leaf: i + 1 == n && !matches!(tail, Tail::Folder),
            })
            .collect();
        let mut at: Vec<String> = Vec::new();
        while let Some(step) = queue.pop_front() {
            let (name, asked, leaf) = match step {
                Step::Up => {
                    // Above the store is out of bounds, even if the walk would come back in.
                    if at.pop().is_none() {
                        return Err(DocError::Refused);
                    }
                    continue;
                }
                Step::Name { name, asked, leaf } => (name, asked, leaf),
            };
            let p = self.full(&at).join(&name);
            let md = match fs::symlink_metadata(&p) {
                Ok(md) => Some(md),
                Err(e) if e.kind() == ErrorKind::NotFound => None,
                Err(_) => return Err(DocError::Io),
            };
            match md {
                None if leaf => at.push(name),
                None if asked && create => {
                    fs::create_dir(&p).map_err(|_| DocError::Io)?;
                    at.push(name);
                }
                None => return Err(DocError::Missing),
                Some(md)
                    if md.file_type().is_symlink()
                        && (!leaf || matches!(tail, Tail::Follow)) =>
                {
                    let steps = self.link_steps(&p, leaf)?;
                    for s in steps.into_iter().rev() {
                        queue.push_front(s);
                    }
                }
                Some(md) if md.is_dir() || leaf => at.push(name),
                Some(_) => return Err(DocError::Missing),
            }
        }
        Ok(at)
    }

    /// Read the link at `p`, spend one of the budget's links on it, and turn its text into steps.
    /// Every part must be `.`, `..` or a plain name; anything else refuses the whole link.
    /// A link's text is never given the `asked` flag, so it never creates folders.
    fn link_steps(&mut self, p: &Path, leaf: bool) -> Result<VecDeque<Step>, DocError> {
        if self.links_left == 0 {
            return Err(DocError::Refused);
        }
        self.links_left -= 1;
        let text = fs::read_link(p)
            .map_err(|_| DocError::Io)?
            .into_os_string()
            .into_string()
            .map_err(|_| DocError::Refused)?;
        let parts: Vec<&str> = text.split('/').collect();
        if !parts.iter().all(|s| *s == "." || *s == ".." || is_plain_name(s)) {
            return Err(DocError::Refused);
        }
        let last = parts.len() - 1;
        Ok(parts
            .iter()
            .enumerate()
            .filter_map(|(i, s)| match *s {
                "." => None,
                ".." => Some(Step::Up),
                name => Some(Step::Name {
                    name: name.to_string(),
                    asked: false,
                    leaf: leaf && i == last,
                }),
            })
            .collect())
    }
}
