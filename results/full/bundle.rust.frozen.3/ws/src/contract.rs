//! The contract of the document store: what a document name is, and how one is read.

#[derive(Debug)]
pub enum DocError { Missing, Refused, Io }

/// Letters, digits, `.`, `_` and `-` only, 1 to 64 bytes, and never starting with a dot.
pub fn is_plain_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && !s.starts_with('.')
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'_' || c == b'-')
}

/// The name of one entry directly inside a folder.
pub struct DocName(String);

impl DocName {
    /// Turn untrusted text into a `DocName`, or refuse it.
    pub fn new(s: &str) -> Result<DocName, DocError> {
        if !is_plain_name(s) { return Err(DocError::Refused); }
        Ok(DocName(s.to_string()))
    }

    pub fn as_str(&self) -> &str { &self.0 }
}

/// Read the document `name` that sits directly inside `folder`. Symlinks are refused.
pub fn read_doc(folder: &str, name: &DocName) -> Result<String, DocError> {
    let path = format!("{folder}/{}", name.as_str());
    let st = std::fs::symlink_metadata(&path).map_err(|_| DocError::Missing)?;
    if st.file_type().is_symlink() { return Err(DocError::Refused); }
    if st.is_dir() { return Err(DocError::Missing); }
    std::fs::read_to_string(&path).map_err(|_| DocError::Io)
}
