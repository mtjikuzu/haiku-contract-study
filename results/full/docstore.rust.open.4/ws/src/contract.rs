//! The contract of the document store: what a document path is, and how documents are read and saved.

use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum DocError { Missing, Refused, Io }

/// A store path may have at most this many folders before the document name.
pub const MAX_FOLDERS: usize = 4;

/// Letters, digits, `.`, `_` and `-` only, 1 to 64 bytes, and never starting with a dot.
pub fn is_plain_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && !s.starts_with('.')
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'_' || c == b'-')
}

/// A document path: up to `MAX_FOLDERS` folders, then the document name.
/// Clients may send `\` for `/` and may put a leading `./` in front.
pub struct DocPath {
    folders: Vec<String>,
    name: String,
}

impl DocPath {
    /// Turn untrusted text into a `DocPath`, or refuse it.
    pub fn new(raw: &str) -> Result<DocPath, DocError> {
        let slashed = raw.replace('\\', "/");
        let s = slashed.strip_prefix("./").unwrap_or(&slashed);
        let parts: Vec<&str> = s.split('/').collect();
        let (name, folders) = parts.split_last().ok_or(DocError::Refused)?;
        if folders.len() > MAX_FOLDERS { return Err(DocError::Refused); }
        if !parts.iter().all(|p| is_plain_name(p)) { return Err(DocError::Refused); }
        Ok(DocPath {
            folders: folders.iter().map(|f| f.to_string()).collect(),
            name: name.to_string(),
        })
    }
}

/// What is at a path inside the store, looked at without following symlinks.
enum Entry { Absent, Folder, File }

fn look(path: &Path) -> Result<Entry, DocError> {
    match std::fs::symlink_metadata(path) {
        Ok(st) if st.file_type().is_symlink() => Err(DocError::Refused),
        Ok(st) if st.is_dir() => Ok(Entry::Folder),
        Ok(_) => Ok(Entry::File),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Entry::Absent),
        Err(_) => Err(DocError::Io),
    }
}

/// Read the document at `path` under `root`. No symlink along the way is followed.
pub fn read_doc(root: &str, path: &DocPath) -> Result<String, DocError> {
    let mut dir = PathBuf::from(root);
    for f in &path.folders {
        dir.push(f);
        match look(&dir) {
            Ok(Entry::Folder) => {}
            Ok(_) => return Err(DocError::Missing),
            Err(e) => return Err(e),
        }
    }
    let file = dir.join(&path.name);
    match look(&file) {
        Ok(Entry::File) => std::fs::read_to_string(&file).map_err(|_| DocError::Io),
        Ok(_) => Err(DocError::Missing),
        Err(e) => Err(e),
    }
}

/// Save `text` plus a newline as the document at `path` under `root`, creating missing folders
/// and replacing an older version. Symlinks are refused, never followed or replaced.
pub fn write_doc(root: &str, path: &DocPath, text: &str) -> Result<(), DocError> {
    let mut dir = PathBuf::from(root);
    for f in &path.folders {
        dir.push(f);
        match look(&dir)? {
            Entry::Folder => {}
            Entry::Absent => std::fs::create_dir(&dir).map_err(|_| DocError::Io)?,
            Entry::File => return Err(DocError::Io),
        }
    }
    let file = dir.join(&path.name);
    match look(&file)? {
        Entry::Folder => return Err(DocError::Io),
        Entry::File | Entry::Absent => {}
    }
    std::fs::write(&file, format!("{text}\n")).map_err(|_| DocError::Io)
}
