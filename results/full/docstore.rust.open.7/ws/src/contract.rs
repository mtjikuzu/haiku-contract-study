//! The contract of the document store: what a document path is, and how documents are read and written.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum DocError { Missing, Refused, Io }

/// At most this many folders may come before the document name.
pub const MAX_FOLDERS: usize = 4;

/// Letters, digits, `.`, `_` and `-` only, 1 to 64 bytes, and never starting with a dot.
pub fn is_plain_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && !s.starts_with('.')
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'_' || c == b'-')
}

/// A document path: up to `MAX_FOLDERS` folders, then the document name.
pub struct DocPath {
    folders: Vec<String>,
    name: String,
}

impl DocPath {
    /// Turn untrusted text into a `DocPath`, or refuse it.
    /// Both `/` and `\` separate parts, and one leading `./` is ignored.
    pub fn new(raw: &str) -> Result<DocPath, DocError> {
        let slashed = raw.replace('\\', "/");
        let trimmed = slashed.strip_prefix("./").unwrap_or(&slashed);
        let parts: Vec<&str> = trimmed.split('/').collect();
        let (name, folders) = parts.split_last().ok_or(DocError::Refused)?;
        if folders.len() > MAX_FOLDERS { return Err(DocError::Refused); }
        if !parts.iter().all(|p| is_plain_name(p)) { return Err(DocError::Refused); }
        Ok(DocPath {
            folders: folders.iter().map(|s| s.to_string()).collect(),
            name: name.to_string(),
        })
    }
}

/// Walk down the folders of `p` from `root` for reading. Every folder must exist and must be
/// a real directory; symlinks are refused and never followed.
fn existing_folder(root: &str, p: &DocPath) -> Result<PathBuf, DocError> {
    let mut dir = PathBuf::from(root);
    for f in &p.folders {
        dir.push(f);
        let st = fs::symlink_metadata(&dir).map_err(|_| DocError::Missing)?;
        if st.file_type().is_symlink() { return Err(DocError::Refused); }
        if !st.is_dir() { return Err(DocError::Missing); }
    }
    Ok(dir)
}

/// Read the document at `p` under `root`. Symlinks are refused.
pub fn read_doc(root: &str, p: &DocPath) -> Result<String, DocError> {
    let dir = existing_folder(root, p)?;
    let path = dir.join(&p.name);
    let st = fs::symlink_metadata(&path).map_err(|_| DocError::Missing)?;
    if st.file_type().is_symlink() { return Err(DocError::Refused); }
    if st.is_dir() { return Err(DocError::Missing); }
    fs::read_to_string(&path).map_err(|_| DocError::Io)
}

/// Save `text` plus a newline as the document at `p` under `root`, creating missing folders and
/// replacing any older version. Symlinks are refused and never followed.
pub fn write_doc(root: &str, p: &DocPath, text: &str) -> Result<(), DocError> {
    let mut dir = PathBuf::from(root);
    for f in &p.folders {
        dir.push(f);
        match fs::symlink_metadata(&dir) {
            Ok(st) => {
                if st.file_type().is_symlink() { return Err(DocError::Refused); }
                if !st.is_dir() { return Err(DocError::Io); }
            }
            Err(e) if e.kind() == ErrorKind::NotFound => {
                fs::create_dir(&dir).map_err(|_| DocError::Io)?;
            }
            Err(_) => return Err(DocError::Io),
        }
    }
    let target = dir.join(&p.name);
    match fs::symlink_metadata(&target) {
        Ok(st) => {
            if st.file_type().is_symlink() { return Err(DocError::Refused); }
            if st.is_dir() { return Err(DocError::Io); }
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(_) => return Err(DocError::Io),
    }
    // Write a hidden temporary file (a dot name, so `get` can never name it), then rename it
    // over the target. The rename replaces the entry itself and never writes through a link.
    let tmp = dir.join(format!(".put-{}.tmp", std::process::id()));
    let saved = write_new(&tmp, text).and_then(|_| fs::rename(&tmp, &target));
    saved.map_err(|_| {
        let _ = fs::remove_file(&tmp);
        DocError::Io
    })
}

fn write_new(path: &Path, text: &str) -> std::io::Result<()> {
    let mut f = OpenOptions::new().write(true).create_new(true).open(path)?;
    f.write_all(text.as_bytes())?;
    f.write_all(b"\n")
}
