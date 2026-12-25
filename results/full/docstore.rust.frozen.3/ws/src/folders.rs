//! Folder paths for documents: parse a customer's path, walk its folders safely, and write documents.
//! Symlinks are never followed, anywhere under the store root.

use crate::contract::{read_doc, DocError, DocName};
use std::io::ErrorKind;

/// At most this many folders may come before the document name.
pub const MAX_FOLDERS: usize = 4;

/// A checked path: folder names under the store root, then the document name.
pub struct DocPath {
    pub folders: Vec<DocName>,
    pub doc: DocName,
}

impl DocPath {
    /// Accepts `/` or `\` as separators and an optional leading `./`.
    /// Every part must be a plain name, and there may be at most `MAX_FOLDERS` folders.
    pub fn parse(raw: &str) -> Result<DocPath, DocError> {
        let mut s = raw.replace('\\', "/");
        while let Some(rest) = s.strip_prefix("./") {
            s = rest.to_string();
        }
        let parts: Vec<&str> = s.split('/').collect();
        if parts.len() > MAX_FOLDERS + 1 {
            return Err(DocError::Refused);
        }
        let mut names = parts
            .iter()
            .map(|p| DocName::new(p))
            .collect::<Result<Vec<DocName>, DocError>>()?;
        let doc = names.pop().ok_or(DocError::Refused)?;
        Ok(DocPath { folders: names, doc })
    }
}

/// Walk existing folders for a read. Each must be a real folder: missing gives `Missing`, a symlink `Refused`.
pub fn folder_for_read(root: &str, folders: &[DocName]) -> Result<String, DocError> {
    let mut dir = root.to_string();
    for f in folders {
        dir = format!("{dir}/{}", f.as_str());
        let st = std::fs::symlink_metadata(&dir).map_err(|e| match e.kind() {
            ErrorKind::NotFound => DocError::Missing,
            _ => DocError::Io,
        })?;
        if st.file_type().is_symlink() {
            return Err(DocError::Refused);
        }
        if !st.is_dir() {
            return Err(DocError::Missing);
        }
    }
    Ok(dir)
}

/// Walk the folders for a write, creating any that are missing. A symlink gives `Refused`, a file in the way `Io`.
pub fn folder_for_write(root: &str, folders: &[DocName]) -> Result<String, DocError> {
    let mut dir = root.to_string();
    for f in folders {
        dir = format!("{dir}/{}", f.as_str());
        match std::fs::symlink_metadata(&dir) {
            Ok(st) if st.file_type().is_symlink() => return Err(DocError::Refused),
            Ok(st) if st.is_dir() => {}
            Ok(_) => return Err(DocError::Io),
            Err(e) if e.kind() == ErrorKind::NotFound => {
                std::fs::create_dir(&dir).map_err(|_| DocError::Io)?;
            }
            Err(_) => return Err(DocError::Io),
        }
    }
    Ok(dir)
}

/// Read a document, after its folder has been checked by `folder_for_read`.
pub fn read(folder: &str, name: &DocName) -> Result<String, DocError> {
    read_doc(folder, name)
}

/// Save `text` plus a newline as document `name` in `folder`, replacing any older version.
/// The text is written to a temporary dot-file and renamed into place. A symlink at the name is `Refused`.
pub fn write_doc(folder: &str, name: &DocName, text: &str) -> Result<(), DocError> {
    let path = format!("{folder}/{}", name.as_str());
    match std::fs::symlink_metadata(&path) {
        Ok(st) if st.file_type().is_symlink() => return Err(DocError::Refused),
        Ok(st) if st.is_dir() => return Err(DocError::Io),
        Ok(_) => {}
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(_) => return Err(DocError::Io),
    }
    // Dot-names can never be a document name, so the temporary file is invisible to `get`.
    let tmp = format!("{folder}/.put-{}.tmp", std::process::id());
    if std::fs::write(&tmp, format!("{text}\n")).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return Err(DocError::Io);
    }
    std::fs::rename(&tmp, &path).map_err(|_| {
        let _ = std::fs::remove_file(&tmp);
        DocError::Io
    })
}
