//! The contract of the document store: what a document path is, and how documents are read and saved.

#[derive(Debug)]
pub enum DocError { Missing, Refused, Io }

/// Letters, digits, `.`, `_` and `-` only, 1 to 64 bytes, and never starting with a dot.
pub fn is_plain_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && !s.starts_with('.')
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'_' || c == b'-')
}

/// Up to 4 folders, then the document name. Every part is a plain name.
pub struct DocPath {
    folders: Vec<String>,
    name: String,
}

impl DocPath {
    /// Turn untrusted text into a `DocPath`, or refuse it.
    /// `\` counts as `/`, and one leading `./` is dropped.
    pub fn new(raw: &str) -> Result<DocPath, DocError> {
        let slashed = raw.replace('\\', "/");
        let trimmed = slashed.strip_prefix("./").unwrap_or(&slashed);
        let mut parts: Vec<&str> = trimmed.split('/').collect();
        let name = parts.pop().ok_or(DocError::Refused)?;
        if parts.len() > 4 || !is_plain_name(name) || !parts.iter().all(|p| is_plain_name(p)) {
            return Err(DocError::Refused);
        }
        Ok(DocPath {
            folders: parts.iter().map(|p| p.to_string()).collect(),
            name: name.to_string(),
        })
    }
}

/// Follow the folders of `path` down from `root` and return the folder that holds the document.
/// Every folder must be a real folder, never a symlink. With `create`, missing folders are made.
fn walk(root: &str, path: &DocPath, create: bool) -> Result<String, DocError> {
    let mut dir = root.to_string();
    for f in &path.folders {
        dir = format!("{dir}/{f}");
        match std::fs::symlink_metadata(&dir) {
            Ok(st) if st.file_type().is_symlink() => return Err(DocError::Refused),
            Ok(st) if st.is_dir() => {}
            Ok(_) => return Err(if create { DocError::Refused } else { DocError::Missing }),
            Err(_) if create => std::fs::create_dir(&dir).map_err(|_| DocError::Io)?,
            Err(_) => return Err(DocError::Missing),
        }
    }
    Ok(dir)
}

/// Read the document at `path` under `root`. Symlinks are refused.
pub fn read_doc(root: &str, path: &DocPath) -> Result<String, DocError> {
    let file = format!("{}/{}", walk(root, path, false)?, path.name);
    let st = std::fs::symlink_metadata(&file).map_err(|_| DocError::Missing)?;
    if st.file_type().is_symlink() { return Err(DocError::Refused); }
    if st.is_dir() { return Err(DocError::Missing); }
    std::fs::read_to_string(&file).map_err(|_| DocError::Io)
}

/// Save `text` plus a newline as the document at `path` under `root`, creating folders and
/// replacing any older version. Symlinks are never written through. The text goes to a temporary
/// file first, which is renamed into place, so the old version stays whole until the new one is ready.
pub fn save_doc(root: &str, path: &DocPath, text: &str) -> Result<(), DocError> {
    let dir = walk(root, path, true)?;
    let file = format!("{dir}/{}", path.name);
    if let Ok(st) = std::fs::symlink_metadata(&file) {
        if st.file_type().is_symlink() || st.is_dir() { return Err(DocError::Refused); }
    }
    let tmp = format!("{dir}/.put-{}.tmp", std::process::id());
    let written = (|| -> std::io::Result<()> {
        use std::io::Write;
        // create_new refuses to open anything already at the temporary name, symlinks included.
        let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.write_all(b"\n")?;
        f.sync_all()
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&tmp);
        return Err(DocError::Io);
    }
    std::fs::rename(&tmp, &file).map_err(|_| {
        let _ = std::fs::remove_file(&tmp);
        DocError::Io
    })
}
