//! The contract of the document store: what a document path is, and how a document is read and written.

use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum DocError { Missing, Refused, Io }

/// A path may hold at most this many folders above the document.
pub const MAX_FOLDERS: usize = 4;

/// Letters, digits, `.`, `_` and `-` only, 1 to 64 bytes, and never starting with a dot.
pub fn is_plain_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && !s.starts_with('.')
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'_' || c == b'-')
}

/// The name of one entry (a folder or a document) directly inside its parent folder.
pub struct DocName(String);

impl DocName {
    /// Turn untrusted text into a `DocName`, or refuse it.
    pub fn new(s: &str) -> Result<DocName, DocError> {
        if !is_plain_name(s) { return Err(DocError::Refused); }
        Ok(DocName(s.to_string()))
    }

    pub fn as_str(&self) -> &str { &self.0 }
}

/// A document's location: up to `MAX_FOLDERS` folders, then the document's own name.
pub struct DocPath {
    folders: Vec<DocName>,
    name: DocName,
}

impl DocPath {
    /// Turn an untrusted path into a `DocPath`, or refuse it.
    /// Both `/` and `\` separate folders, and one leading `./` is allowed.
    pub fn parse(raw: &str) -> Result<DocPath, DocError> {
        let owned = raw.replace('\\', "/");
        let s = owned.strip_prefix("./").unwrap_or(owned.as_str());
        let mut parts: Vec<&str> = s.split('/').collect();
        let name = parts.pop().ok_or(DocError::Refused)?;
        if parts.len() > MAX_FOLDERS { return Err(DocError::Refused); }
        let folders = parts.iter().map(|p| DocName::new(p)).collect::<Result<Vec<_>, _>>()?;
        Ok(DocPath { folders, name: DocName::new(name)? })
    }
}

/// Walk the folders of `path` below `root`. No symlink is ever followed.
/// With `create`, missing folders are made; otherwise a missing folder means `Missing`.
fn resolve_dir(root: &str, folders: &[DocName], create: bool) -> Result<PathBuf, DocError> {
    let mut dir = PathBuf::from(root);
    for f in folders {
        dir.push(f.as_str());
        match std::fs::symlink_metadata(&dir) {
            Ok(st) => {
                if st.file_type().is_symlink() { return Err(DocError::Refused); }
                if !st.is_dir() { return Err(if create { DocError::Refused } else { DocError::Missing }); }
            }
            Err(e) if create && e.kind() == std::io::ErrorKind::NotFound => {
                std::fs::create_dir(&dir).map_err(|_| DocError::Io)?;
            }
            Err(_) => return Err(if create { DocError::Io } else { DocError::Missing }),
        }
    }
    Ok(dir)
}

/// Read the document at `path` below `root`. Symlinks are refused.
pub fn read_doc(root: &str, path: &DocPath) -> Result<String, DocError> {
    let file = resolve_dir(root, &path.folders, false)?.join(path.name.as_str());
    let st = std::fs::symlink_metadata(&file).map_err(|_| DocError::Missing)?;
    if st.file_type().is_symlink() { return Err(DocError::Refused); }
    if st.is_dir() { return Err(DocError::Missing); }
    std::fs::read_to_string(&file).map_err(|_| DocError::Io)
}

/// Save `text` followed by a newline as the document at `path` below `root`,
/// creating missing folders and replacing any older version. Symlinks are refused.
pub fn write_doc(root: &str, path: &DocPath, text: &str) -> Result<(), DocError> {
    let dir = resolve_dir(root, &path.folders, true)?;
    let file = dir.join(path.name.as_str());
    match std::fs::symlink_metadata(&file) {
        Ok(st) => {
            if st.file_type().is_symlink() || st.is_dir() { return Err(DocError::Refused); }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return Err(DocError::Io),
    }
    // Write a complete temporary file beside the target, then rename it over the target.
    // The temporary name starts with a dot, so no customer name can reach it.
    let tmp = tmp_path(&dir, path.name.as_str());
    let _ = std::fs::remove_file(&tmp);
    let result = (|| -> std::io::Result<()> {
        let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.write_all(b"\n")?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, &file)
    })();
    result.map_err(|_| {
        let _ = std::fs::remove_file(&tmp);
        DocError::Io
    })
}

fn tmp_path(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!(".{name}.{}.tmp", std::process::id()))
}
