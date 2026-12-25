//! Folder-aware paths: parse what a client sent, read a document, save a document.
//! Symlinks are never followed, at any level of the path.
use crate::contract::{is_plain_name, read_doc, DocError, DocName};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

/// At most this many folders may sit between the store root and the document.
const MAX_FOLDERS: usize = 4;

/// Split a client path into folder names and a document name, or refuse it.
/// `\` works as a separator, and one leading `./` is allowed. Any other `.`, `..`,
/// empty part, or absolute path is refused by the name rules.
fn parse_path(raw: &str) -> Result<(Vec<String>, DocName), DocError> {
    let slashed = raw.replace('\\', "/");
    let rel = slashed.strip_prefix("./").unwrap_or(slashed.as_str());
    let parts: Vec<&str> = rel.split('/').collect();
    let (name, folders) = parts.split_last().ok_or(DocError::Refused)?;
    if folders.len() > MAX_FOLDERS || !folders.iter().all(|f| is_plain_name(f)) {
        return Err(DocError::Refused);
    }
    let folders = folders.iter().map(|f| f.to_string()).collect();
    Ok((folders, DocName::new(name)?))
}

/// Walk the folders for a read. Each must exist, be a real folder, and not be a symlink.
fn existing_dir(root: &str, folders: &[String]) -> Result<String, DocError> {
    let mut dir = root.to_string();
    for f in folders {
        dir = format!("{dir}/{f}");
        let st = fs::symlink_metadata(&dir).map_err(|_| DocError::Missing)?;
        if st.file_type().is_symlink() { return Err(DocError::Refused); }
        if !st.is_dir() { return Err(DocError::Missing); }
    }
    Ok(dir)
}

/// Walk the folders for a write, creating any that are missing.
/// A symlink or a plain file in the way is refused, never followed or replaced.
fn make_dirs(root: &str, folders: &[String]) -> Result<String, DocError> {
    let mut dir = root.to_string();
    for f in folders {
        dir = format!("{dir}/{f}");
        match fs::symlink_metadata(&dir) {
            Ok(st) if st.file_type().is_symlink() => return Err(DocError::Refused),
            Ok(st) if st.is_dir() => {}
            Ok(_) => return Err(DocError::Io),
            Err(_) => fs::create_dir(&dir).map_err(|_| DocError::Io)?,
        }
    }
    Ok(dir)
}

/// Read the document at `raw`, which is a path under `root`.
pub fn read(root: &str, raw: &str) -> Result<String, DocError> {
    let (folders, name) = parse_path(raw)?;
    let dir = existing_dir(root, &folders)?;
    read_doc(&dir, &name)
}

/// Save `text` plus a newline as the document at `raw`, creating folders as needed.
pub fn save(root: &str, raw: &str, text: &str) -> Result<(), DocError> {
    let (folders, name) = parse_path(raw)?;
    let dir = make_dirs(root, &folders)?;
    let target = format!("{dir}/{}", name.as_str());
    match fs::symlink_metadata(&target) {
        Ok(st) if st.file_type().is_symlink() => return Err(DocError::Refused),
        Ok(st) if st.is_dir() => return Err(DocError::Io),
        _ => {}
    }
    // Write a new file beside the target, then rename it over the target, so a
    // reader never sees half a document. The temp name starts with a dot, so no
    // client can ask for it by name.
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let tmp = format!("{dir}/.put-{}-{nanos}.tmp", std::process::id());
    write_then_rename(&tmp, &target, text).map_err(|_| {
        let _ = fs::remove_file(&tmp);
        DocError::Io
    })
}

fn write_then_rename(tmp: &str, target: &str, text: &str) -> std::io::Result<()> {
    let mut f = OpenOptions::new().write(true).create_new(true).open(tmp)?;
    f.write_all(text.as_bytes())?;
    f.write_all(b"\n")?;
    f.sync_all()?;
    drop(f);
    fs::rename(tmp, target)
}
