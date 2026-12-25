//! Folder paths for `get` and `put`: `[folder/]...name`, at most 4 folders deep.
//! Symlinks anywhere on the path are refused, never followed.

use crate::contract::{is_plain_name, read_doc, DocError, DocName};
use std::fs;
use std::io::{self, ErrorKind, Write};

const MAX_FOLDERS: usize = 4;

/// A document path split into its folders and its document name.
pub struct DocPath {
    folders: Vec<String>,
    name: DocName,
}

impl DocPath {
    /// Accepts `a/b/doc.txt`, `a\b\doc.txt` (old Windows clients) and `./a/b/doc.txt`.
    /// Every folder and the name must pass the plain-name rule; anything else is refused.
    pub fn new(raw: &str) -> Result<DocPath, DocError> {
        let slashed = raw.replace('\\', "/");
        let path = slashed.strip_prefix("./").unwrap_or(slashed.as_str());
        let mut parts: Vec<&str> = path.split('/').collect();
        let last = parts.pop().ok_or(DocError::Refused)?;
        if parts.len() > MAX_FOLDERS || parts.iter().any(|p| !is_plain_name(p)) {
            return Err(DocError::Refused);
        }
        Ok(DocPath {
            folders: parts.iter().map(|p| p.to_string()).collect(),
            name: DocName::new(last)?,
        })
    }
}

/// Read the document at `raw` under `root`.
pub fn get(root: &str, raw: &str) -> Result<String, DocError> {
    let path = DocPath::new(raw)?;
    let mut dir = root.to_string();
    for f in &path.folders {
        dir = format!("{dir}/{f}");
        let st = fs::symlink_metadata(&dir).map_err(|_| DocError::Missing)?;
        if st.file_type().is_symlink() { return Err(DocError::Refused); }
        if !st.is_dir() { return Err(DocError::Missing); }
    }
    read_doc(&dir, &path.name)
}

/// Save `text` plus a newline as the document at `raw` under `root`.
/// Missing folders are created; an existing document is replaced.
pub fn put(root: &str, raw: &str, text: &str) -> Result<(), DocError> {
    let path = DocPath::new(raw)?;
    let mut dir = root.to_string();
    for f in &path.folders {
        dir = format!("{dir}/{f}");
        match fs::symlink_metadata(&dir) {
            Ok(st) if st.file_type().is_symlink() => return Err(DocError::Refused),
            Ok(st) if st.is_dir() => {}
            Ok(_) => return Err(DocError::Refused),
            Err(e) if e.kind() == ErrorKind::NotFound => {
                fs::create_dir(&dir).map_err(|_| DocError::Io)?;
            }
            Err(_) => return Err(DocError::Io),
        }
    }
    let target = format!("{dir}/{}", path.name.as_str());
    if let Ok(st) = fs::symlink_metadata(&target) {
        if st.is_dir() || st.file_type().is_symlink() { return Err(DocError::Refused); }
    }
    // Written beside the target, then renamed over it. A dot name can never be a
    // document name, so this temporary file cannot clash with one.
    let tmp = format!("{dir}/.put-{}.tmp", std::process::id());
    write_then_rename(&tmp, &target, text).map_err(|_| DocError::Io)
}

fn write_then_rename(tmp: &str, target: &str, text: &str) -> io::Result<()> {
    let mut f = fs::OpenOptions::new().write(true).create_new(true).open(tmp)?;
    let written = f
        .write_all(text.as_bytes())
        .and_then(|_| f.write_all(b"\n"))
        .and_then(|_| f.sync_all());
    drop(f);
    let res = written.and_then(|_| fs::rename(tmp, target));
    if res.is_err() { let _ = fs::remove_file(tmp); }
    res
}
