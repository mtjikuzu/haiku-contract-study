//! The contract of the document store: what a document path is, and how documents are read and written.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum DocError { Missing, Refused, Io }

/// At most this many folders before the document name.
const MAX_FOLDERS: usize = 4;

/// Letters, digits, `.`, `_` and `-` only, 1 to 64 bytes, and never starting with a dot.
pub fn is_plain_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && !s.starts_with('.')
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'_' || c == b'-')
}

/// A document path: up to four folder names, then the document name. Every part is a plain name.
pub struct DocPath {
    folders: Vec<String>,
    name: String,
}

impl DocPath {
    /// Turn untrusted text into a `DocPath`, or refuse it.
    /// Old Windows clients send `\` as the separator, and some clients put `./` in front.
    pub fn parse(raw: &str) -> Result<DocPath, DocError> {
        let unified = raw.replace('\\', "/");
        let trimmed = unified.strip_prefix("./").unwrap_or(&unified);
        let mut parts: Vec<&str> = trimmed.split('/').collect();
        let name = parts.pop().ok_or(DocError::Refused)?;
        if parts.len() > MAX_FOLDERS { return Err(DocError::Refused); }
        if !is_plain_name(name) || !parts.iter().all(|p| is_plain_name(p)) {
            return Err(DocError::Refused);
        }
        Ok(DocPath {
            folders: parts.iter().map(|p| p.to_string()).collect(),
            name: name.to_string(),
        })
    }
}

/// What is at one folder level of a document path.
enum Level { Dir, Absent, NotDir }

/// Look at one folder level. A symlink is refused, never followed.
fn folder_level(path: &Path) -> Result<Level, DocError> {
    match fs::symlink_metadata(path) {
        Ok(st) if st.file_type().is_symlink() => Err(DocError::Refused),
        Ok(st) if st.is_dir() => Ok(Level::Dir),
        Ok(_) => Ok(Level::NotDir),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Level::Absent),
        Err(_) => Err(DocError::Io),
    }
}

/// Read the document at `doc`. Symlinks anywhere on the path are refused.
pub fn read_doc(root: &str, doc: &DocPath) -> Result<String, DocError> {
    let mut dir = PathBuf::from(root);
    for f in &doc.folders {
        dir.push(f);
        match folder_level(&dir)? {
            Level::Dir => {}
            Level::Absent | Level::NotDir => return Err(DocError::Missing),
        }
    }
    let path = dir.join(&doc.name);
    let st = fs::symlink_metadata(&path).map_err(|_| DocError::Missing)?;
    if st.file_type().is_symlink() { return Err(DocError::Refused); }
    if st.is_dir() { return Err(DocError::Missing); }
    fs::read_to_string(&path).map_err(|_| DocError::Io)
}

/// Save `text` followed by a newline as the document at `doc`, creating missing folders
/// and replacing any older version. Symlinks anywhere on the path are refused.
pub fn write_doc(root: &str, doc: &DocPath, text: &str) -> Result<(), DocError> {
    // Walk down one level at a time. Each level is checked before anything is created below it.
    let mut dir = PathBuf::from(root);
    for f in &doc.folders {
        dir.push(f);
        match folder_level(&dir)? {
            Level::Dir => {}
            Level::Absent => fs::create_dir(&dir).map_err(|_| DocError::Io)?,
            Level::NotDir => return Err(DocError::Io),
        }
    }
    let target = dir.join(&doc.name);
    match fs::symlink_metadata(&target) {
        Ok(st) if st.file_type().is_symlink() => return Err(DocError::Refused),
        Ok(st) if st.is_dir() => return Err(DocError::Io),
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err(DocError::Io),
    }

    // Write to a temporary name that no document name can have (it starts with a dot), then rename over.
    let tmp = dir.join(format!(".put-{}.tmp", std::process::id()));
    let _ = fs::remove_file(&tmp);
    let result = (|| -> std::io::Result<()> {
        let mut f = fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.write_all(b"\n")?;
        f.sync_all()?;
        fs::rename(&tmp, &target)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
        return Err(DocError::Io);
    }
    Ok(())
}
