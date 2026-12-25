//! The contract of the document store: what a document path is, and how documents are read and written.

use std::fs;
use std::io::{ErrorKind, Write};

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

/// A document path: up to `MAX_FOLDERS` folder names, then the document name.
pub struct DocPath {
    folders: Vec<String>,
    name: String,
}

impl DocPath {
    /// Turn untrusted text into a `DocPath`, or refuse it.
    /// Old Windows clients send `\` as the separator, and some clients put `./` in front.
    pub fn new(raw: &str) -> Result<DocPath, DocError> {
        let slashed = raw.replace('\\', "/");
        let path = slashed.strip_prefix("./").unwrap_or(slashed.as_str());
        let parts: Vec<&str> = path.split('/').collect();
        let (name, folders) = parts.split_last().ok_or(DocError::Refused)?;
        if folders.len() > MAX_FOLDERS
            || !is_plain_name(name)
            || !folders.iter().all(|f| is_plain_name(f))
        {
            return Err(DocError::Refused);
        }
        Ok(DocPath {
            folders: folders.iter().map(|f| f.to_string()).collect(),
            name: name.to_string(),
        })
    }
}

/// Walk the folders of `p` under `root`. Every folder must be a real folder: a symlink is refused
/// and is never followed. A missing folder is `Missing`, or is created when `create` is set.
/// A folder that exists but is not a directory is `Missing`.
fn walk(root: &str, p: &DocPath, create: bool) -> Result<String, DocError> {
    let mut dir = root.to_string();
    for f in &p.folders {
        dir = format!("{dir}/{f}");
        match fs::symlink_metadata(&dir) {
            Ok(st) if st.file_type().is_symlink() => return Err(DocError::Refused),
            Ok(st) if st.is_dir() => {}
            Ok(_) => return Err(DocError::Missing),
            Err(e) if e.kind() == ErrorKind::NotFound && create => {
                fs::create_dir(&dir).map_err(|_| DocError::Io)?;
            }
            Err(e) if e.kind() == ErrorKind::NotFound => return Err(DocError::Missing),
            Err(_) => return Err(DocError::Io),
        }
    }
    Ok(dir)
}

/// Read the document at `p` under `root`. Symlinks are refused.
pub fn read_doc(root: &str, p: &DocPath) -> Result<String, DocError> {
    let dir = walk(root, p, false)?;
    let path = format!("{dir}/{}", p.name);
    let st = fs::symlink_metadata(&path).map_err(|_| DocError::Missing)?;
    if st.file_type().is_symlink() { return Err(DocError::Refused); }
    if st.is_dir() { return Err(DocError::Missing); }
    fs::read_to_string(&path).map_err(|_| DocError::Io)
}

/// Save `text` followed by a newline as the document at `p` under `root`, creating missing folders
/// and replacing an older version. Symlinks are refused and never followed.
pub fn write_doc(root: &str, p: &DocPath, text: &str) -> Result<(), DocError> {
    let dir = walk(root, p, true).map_err(|e| match e {
        DocError::Missing => DocError::Io,
        other => other,
    })?;
    let path = format!("{dir}/{}", p.name);
    match fs::symlink_metadata(&path) {
        Ok(st) if st.file_type().is_symlink() || st.is_dir() => return Err(DocError::Refused),
        Ok(_) => {}
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(_) => return Err(DocError::Io),
    }
    // Write a new temporary file, then rename it over the name. `create_new` never opens an
    // existing entry, and rename replaces the directory entry itself, so no symlink is followed.
    // The temporary name starts with a dot, so `get` can never read it.
    let tmp = format!("{dir}/.put-{}.tmp", std::process::id());
    let _ = fs::remove_file(&tmp);
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|_| DocError::Io)?;
    let content = format!("{text}\n");
    let written = f.write_all(content.as_bytes()).and_then(|_| f.sync_all());
    drop(f);
    if written.is_err() {
        let _ = fs::remove_file(&tmp);
        return Err(DocError::Io);
    }
    fs::rename(&tmp, &path).map_err(|_| {
        let _ = fs::remove_file(&tmp);
        DocError::Io
    })
}
