//! Folder paths and the reads and writes the command loop makes inside the store.
//! Every folder on the way to a document is checked, so a symlink anywhere on the path is refused.

use crate::contract::{read_doc, DocError, DocName};
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};

/// Most folders a document path may have above the document itself.
const MAX_FOLDERS: usize = 4;

/// A parsed document path: up to `MAX_FOLDERS` folders, then the document name.
pub struct DocPath {
    folders: Vec<DocName>,
    name: DocName,
}

impl DocPath {
    /// Accepts `a/b/file`, `a\b\file` (old Windows clients) and a leading `./`.
    /// Every part must pass the plain-name rule, so `..`, `.`, absolute paths and empty parts are refused.
    pub fn parse(raw: &str) -> Result<DocPath, DocError> {
        let slashed = raw.replace('\\', "/");
        let mut rest = slashed.as_str();
        while let Some(r) = rest.strip_prefix("./") {
            rest = r;
        }
        let parts: Vec<&str> = rest.split('/').collect();
        let (name, folders) = parts.split_last().ok_or(DocError::Refused)?;
        if folders.len() > MAX_FOLDERS {
            return Err(DocError::Refused);
        }
        let folders = folders
            .iter()
            .map(|f| DocName::new(f))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(DocPath { folders, name: DocName::new(name)? })
    }
}

/// Walk from `root` through `folders` and return the folder's path.
/// With `create`, missing folders are made. Without it, a missing folder is `Missing`.
/// A symlink is always `Refused`, and so is a file where a folder should be when writing.
fn folder_path(root: &str, folders: &[DocName], create: bool) -> Result<String, DocError> {
    let mut cur = root.to_string();
    for f in folders {
        let next = format!("{cur}/{}", f.as_str());
        match fs::symlink_metadata(&next) {
            Ok(st) => {
                if st.file_type().is_symlink() {
                    return Err(DocError::Refused);
                }
                if !st.is_dir() {
                    return Err(if create { DocError::Refused } else { DocError::Missing });
                }
            }
            Err(e) if e.kind() == ErrorKind::NotFound => {
                if !create {
                    return Err(DocError::Missing);
                }
                fs::create_dir(&next).map_err(|_| DocError::Io)?;
            }
            Err(_) => return Err(DocError::Io),
        }
        cur = next;
    }
    Ok(cur)
}

/// Read the document at `path`. Symlinks anywhere on the path are refused.
pub fn get(root: &str, path: &DocPath) -> Result<String, DocError> {
    let dir = folder_path(root, &path.folders, false)?;
    read_doc(&dir, &path.name)
}

/// Save `text` plus a newline as the document at `path`, creating folders and replacing any older version.
/// The text goes to a hidden temporary file first and is then renamed into place.
pub fn put(root: &str, path: &DocPath, text: &str) -> Result<(), DocError> {
    let dir = folder_path(root, &path.folders, true)?;
    let target = format!("{dir}/{}", path.name.as_str());
    match fs::symlink_metadata(&target) {
        Ok(st) => {
            if st.file_type().is_symlink() || st.is_dir() {
                return Err(DocError::Refused);
            }
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(_) => return Err(DocError::Io),
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    // A leading dot makes this name invalid for documents, so readers never see it.
    let tmp = format!("{dir}/.put-{}-{nanos}", std::process::id());
    let result = (|| -> std::io::Result<()> {
        // create_new never opens an existing path, so a planted symlink cannot be followed.
        let mut f = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.write_all(b"\n")?;
        f.sync_all()?;
        fs::rename(&tmp, &target)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result.map_err(|_| DocError::Io)
}
