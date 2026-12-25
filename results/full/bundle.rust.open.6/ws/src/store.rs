//! Walking the store, and the four operations on it.
//!
//! Links are never followed by the operating system. The walker looks at one entry at a time with
//! `lstat`, reads a link's text, and walks that text itself, keeping a stack of real folder names
//! from the store root. So `..` means what `cd -P` means, and any step out of the root is refused.

use crate::contract::{is_plain_name, DocError};
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};

/// How many links one command may follow.
const MAX_LINKS: u32 = 8;

enum Step {
    /// `.`
    Stay,
    /// `..`
    Up,
    /// A name. The flag says it came from the request (so it may be created), not from link text.
    Name(String, bool),
}

/// Where a walk ended.
enum Place {
    /// A folder, as its names from the store root.
    Dir(Vec<String>),
    /// A regular file, `name`, inside the folder `dir`.
    File(Vec<String>, String),
}

/// State kept for one command: links followed so far, and folders created so far.
#[derive(Default)]
struct Run {
    links: u32,
    created: Vec<PathBuf>,
}

fn io_err(_: std::io::Error) -> DocError {
    DocError::Io
}

fn phys(root: &Path, dir: &[String], name: &str) -> PathBuf {
    let mut p = root.to_path_buf();
    for d in dir {
        p.push(d);
    }
    p.push(name);
    p
}

/// What is at `path` itself, without following it. `None` if nothing is there.
fn lstat(path: &Path) -> Result<Option<fs::Metadata>, DocError> {
    match fs::symlink_metadata(path) {
        Ok(m) => Ok(Some(m)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io_err(e)),
    }
}

fn request_steps(names: &[String]) -> VecDeque<Step> {
    names.iter().map(|n| Step::Name(n.clone(), true)).collect()
}

/// The steps a link's text stands for. Any part that is not `.`, `..` or a plain name refuses.
fn link_steps(text: &str) -> Result<Vec<Step>, DocError> {
    if text.starts_with('/') {
        return Err(DocError::Refused);
    }
    text.split('/')
        .map(|p| match p {
            "." => Ok(Step::Stay),
            ".." => Ok(Step::Up),
            n if is_plain_name(n) => Ok(Step::Name(n.to_string(), false)),
            _ => Err(DocError::Refused),
        })
        .collect()
}

/// Walk `steps` from the store root.
///
/// `create`: missing folders named by the request are made (only `put` asks for this).
/// `want_doc`: the last entry may be a regular file; otherwise it must be a folder.
fn walk(root: &Path, steps: VecDeque<Step>, create: bool, want_doc: bool, run: &mut Run) -> Result<Place, DocError> {
    let mut todo = steps;
    let mut dir: Vec<String> = Vec::new();
    loop {
        let Some(step) = todo.pop_front() else {
            return Ok(Place::Dir(dir));
        };
        let (name, from_request) = match step {
            Step::Stay => continue,
            Step::Up => {
                dir.pop().ok_or(DocError::Refused)?;
                continue;
            }
            Step::Name(name, from_request) => (name, from_request),
        };
        let last = todo.is_empty();
        let path = phys(root, &dir, &name);
        let Some(meta) = lstat(&path)? else {
            if !(create && from_request) {
                return Err(DocError::Missing);
            }
            fs::create_dir(&path).map_err(io_err)?;
            run.created.push(path);
            dir.push(name);
            continue;
        };
        let ft = meta.file_type();
        if ft.is_symlink() {
            run.links += 1;
            if run.links > MAX_LINKS {
                return Err(DocError::Refused);
            }
            let text = fs::read_link(&path).map_err(io_err)?;
            let text = text.to_str().ok_or(DocError::Refused)?;
            for s in link_steps(text)?.into_iter().rev() {
                todo.push_front(s);
            }
        } else if ft.is_dir() {
            dir.push(name);
        } else if want_doc && last && ft.is_file() {
            return Ok(Place::File(dir, name));
        } else {
            // A file in the middle of a path, or something that is not a folder where one is needed.
            return Err(if want_doc && last && !ft.is_file() { DocError::Refused } else { DocError::Missing });
        }
    }
}

/// Walk names that must all be folders. Returns the folder's physical names from the root.
fn walk_dir(root: &Path, names: &[String], create: bool, run: &mut Run) -> Result<Vec<String>, DocError> {
    match walk(root, request_steps(names), create, false, run)? {
        Place::Dir(dir) => Ok(dir),
        Place::File(..) => Err(DocError::Missing),
    }
}

fn split_leaf(names: &[String]) -> Result<(&String, &[String]), DocError> {
    names.split_last().ok_or(DocError::Refused)
}

/// `get`: the text of the document, untrimmed.
pub fn get(root: &Path, names: &[String]) -> Result<String, DocError> {
    let mut run = Run::default();
    match walk(root, request_steps(names), false, true, &mut run)? {
        Place::File(dir, name) => fs::read_to_string(phys(root, &dir, &name)).map_err(io_err),
        Place::Dir(_) => Err(DocError::Missing),
    }
}

/// `put`: save `text` and a newline as the document at `names`, replacing an older version.
pub fn put(root: &Path, names: &[String], text: &str) -> Result<(), DocError> {
    let mut run = Run::default();
    let result = put_in(root, names, text, &mut run);
    if result.is_err() {
        // Undo any folders this command made; they are empty, so remove_dir can take them.
        for p in run.created.iter().rev() {
            let _ = fs::remove_dir(p);
        }
    }
    result
}

fn put_in(root: &Path, names: &[String], text: &str, run: &mut Run) -> Result<(), DocError> {
    let (leaf, parents) = split_leaf(names)?;
    let dir = walk_dir(root, parents, true, run)?;
    let path = phys(root, &dir, leaf);
    match lstat(&path)? {
        None => {}
        Some(m) if m.is_file() => {}
        Some(_) => return Err(DocError::Refused),
    }
    fs::write(&path, format!("{text}\n")).map_err(io_err)
}

/// `link`: make the last name of `names` a symlink whose text is `target`.
pub fn link(root: &Path, names: &[String], target: &str) -> Result<(), DocError> {
    if target.is_empty() || target.starts_with('/') {
        return Err(DocError::Refused);
    }
    let mut run = Run::default();
    let (leaf, parents) = split_leaf(names)?;
    let dir = walk_dir(root, parents, false, &mut run)?;
    let path = phys(root, &dir, leaf);
    if lstat(&path)?.is_some() {
        return Err(DocError::Refused);
    }
    std::os::unix::fs::symlink(target, &path).map_err(io_err)
}

/// `move`: rename whatever is at `from` to `to`. Links are moved, not followed.
pub fn move_entry(root: &Path, from: &[String], to: &[String]) -> Result<(), DocError> {
    let mut run = Run::default();

    let (from_leaf, from_parents) = split_leaf(from)?;
    let from_dir = walk_dir(root, from_parents, false, &mut run)?;
    let from_path = phys(root, &from_dir, from_leaf);
    let from_meta = lstat(&from_path)?.ok_or(DocError::Missing)?;

    let (to_leaf, to_parents) = split_leaf(to)?;
    let to_dir = walk_dir(root, to_parents, false, &mut run)?;
    let to_path = phys(root, &to_dir, to_leaf);
    if lstat(&to_path)?.is_some() {
        return Err(DocError::Refused);
    }

    if from_meta.is_dir() {
        let mut moved = from_dir.clone();
        moved.push(from_leaf.clone());
        if to_dir.starts_with(&moved) {
            return Err(DocError::Refused);
        }
    }
    fs::rename(&from_path, &to_path).map_err(io_err)
}
