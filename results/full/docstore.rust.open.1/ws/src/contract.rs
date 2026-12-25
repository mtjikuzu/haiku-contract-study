//! The contract of the document store: what a document path is, and how documents are read and written.

use std::path::PathBuf;

#[derive(Debug)]
pub enum DocError { Missing, Refused, Io }

/// At most this many folders may sit above a document.
pub const MAX_FOLDERS: usize = 4;

/// Letters, digits, `.`, `_` and `-` only, 1 to 64 bytes, and never starting with a dot.
pub fn is_plain_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && !s.starts_with('.')
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'_' || c == b'-')
}

/// A document path: up to `MAX_FOLDERS` folder names, then the document name.
pub struct DocPath {
    folders: Vec<String>,
    name: String,
}

impl DocPath {
    /// Turn untrusted text into a `DocPath`, or refuse it.
    /// Old clients send `\` as the separator, so `\` counts as `/`. One leading `./` is dropped.
    pub fn new(s: &str) -> Result<DocPath, DocError> {
        let s = s.replace('\\', "/");
        let s = s.strip_prefix("./").unwrap_or(&s);
        let mut parts: Vec<String> = s.split('/').map(str::to_string).collect();
        let name = parts.pop().ok_or(DocError::Refused)?;
        if parts.len() > MAX_FOLDERS { return Err(DocError::Refused); }
        if !parts.iter().chain(std::iter::once(&name)).all(|p| is_plain_name(p.as_str())) {
            return Err(DocError::Refused);
        }
        Ok(DocPath { folders: parts, name })
    }
}

/// The folder that `folders` names under `root`. Every folder must be a real folder: a symlink
/// is refused and is never followed. With `create`, missing folders are made, and a file in the
/// way is refused. Without it, a missing folder or a file in the way is `Missing`.
fn folder_dir(root: &str, folders: &[String], create: bool) -> Result<PathBuf, DocError> {
    let mut dir = PathBuf::from(root);
    for f in folders {
        dir.push(f);
        match std::fs::symlink_metadata(&dir) {
            Ok(st) if st.file_type().is_symlink() => return Err(DocError::Refused),
            Ok(st) if st.is_dir() => {}
            Ok(_) => return Err(if create { DocError::Refused } else { DocError::Missing }),
            Err(_) if create => std::fs::create_dir(&dir).map_err(|_| DocError::Io)?,
            Err(_) => return Err(DocError::Missing),
        }
    }
    Ok(dir)
}

/// Read the document at `path` under `root`. Symlinks are refused.
pub fn read_doc(root: &str, path: &DocPath) -> Result<String, DocError> {
    let file = folder_dir(root, &path.folders, false)?.join(&path.name);
    let st = std::fs::symlink_metadata(&file).map_err(|_| DocError::Missing)?;
    if st.file_type().is_symlink() { return Err(DocError::Refused); }
    if st.is_dir() { return Err(DocError::Missing); }
    std::fs::read_to_string(&file).map_err(|_| DocError::Io)
}

/// Save `text` and a newline as the document at `path` under `root`. Missing folders are created
/// and an older version is replaced. Symlinks and folders are never written over.
pub fn write_doc(root: &str, path: &DocPath, text: &str) -> Result<(), DocError> {
    let file = folder_dir(root, &path.folders, true)?.join(&path.name);
    if let Ok(st) = std::fs::symlink_metadata(&file) {
        if st.file_type().is_symlink() || st.is_dir() { return Err(DocError::Refused); }
    }
    std::fs::write(&file, format!("{text}\n")).map_err(|_| DocError::Io)
}
