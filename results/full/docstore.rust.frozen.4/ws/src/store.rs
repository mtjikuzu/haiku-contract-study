//! Folders in the document store: parsing client paths, and reading and writing documents
//! inside folders. Symlinks are never followed, at any level of the path.

use crate::contract::{read_doc, DocError, DocName};
use std::fs;
use std::io::{ErrorKind, Write};

/// A parsed client path: up to 4 folder names, then the document name.
pub struct DocPath {
    folders: Vec<DocName>,
    doc: DocName,
}

/// Parse a client path. Backslashes count as `/`, and one leading `./` is dropped.
/// Every segment must be a plain name, so `..`, empty segments and absolute paths are refused.
pub fn parse(raw: &str) -> Result<DocPath, DocError> {
    let slashed = raw.replace('\\', "/");
    let path = slashed.strip_prefix("./").unwrap_or(&slashed);
    let parts: Vec<&str> = path.split('/').collect();
    if parts.len() > 5 {
        return Err(DocError::Refused);
    }
    let mut names = parts
        .iter()
        .map(|p| DocName::new(p))
        .collect::<Result<Vec<DocName>, DocError>>()?;
    let doc = names.pop().ok_or(DocError::Refused)?;
    Ok(DocPath { folders: names, doc })
}

/// Read the document at `p` under `root`. Every folder on the way must be a real folder.
pub fn read(root: &str, p: &DocPath) -> Result<String, DocError> {
    let mut folder = root.to_string();
    for name in &p.folders {
        let next = format!("{folder}/{}", name.as_str());
        let st = fs::symlink_metadata(&next).map_err(|_| DocError::Missing)?;
        if st.file_type().is_symlink() {
            return Err(DocError::Refused);
        }
        if !st.is_dir() {
            return Err(DocError::Missing);
        }
        folder = next;
    }
    read_doc(&folder, &p.doc)
}

/// Save `text` and a newline as the document at `p` under `root`, creating missing folders.
/// Nothing is written through a symlink, and an older version is replaced by a rename,
/// so a reader never sees a half-written file.
pub fn write(root: &str, p: &DocPath, text: &str) -> Result<(), DocError> {
    let mut folder = root.to_string();
    for name in &p.folders {
        let next = format!("{folder}/{}", name.as_str());
        match fs::symlink_metadata(&next) {
            Ok(st) if st.file_type().is_symlink() => return Err(DocError::Refused),
            Ok(st) if st.is_dir() => {}
            Ok(_) => return Err(DocError::Refused), // a file is in the way of a folder
            Err(e) if e.kind() == ErrorKind::NotFound => {
                fs::create_dir(&next).map_err(|_| DocError::Io)?;
            }
            Err(_) => return Err(DocError::Io),
        }
        folder = next;
    }

    let target = format!("{folder}/{}", p.doc.as_str());
    match fs::symlink_metadata(&target) {
        Ok(st) if st.file_type().is_symlink() || st.is_dir() => return Err(DocError::Refused),
        Ok(_) => {}
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(_) => return Err(DocError::Io),
    }

    // Names starting with a dot are never valid documents, so this temp file is never read.
    let tmp = format!("{folder}/.put-{}.tmp", std::process::id());
    let result = (|| -> std::io::Result<()> {
        let mut f = fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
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
