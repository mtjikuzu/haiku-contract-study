//! The contract of the document store: which names, paths and link texts are allowed.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocError {
    Missing,
    Refused,
    Io,
    /// A command that is missing an argument.
    Usage,
}

/// Letters, digits, `.`, `_` and `-` only, 1 to 64 bytes, and never starting with a dot.
pub fn is_plain_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && !s.starts_with('.')
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'_' || c == b'-')
}

/// A path from a customer: 1 to 8 plain names separated by `/`.
pub fn parse_path(raw: &str) -> Result<Vec<String>, DocError> {
    let names: Vec<&str> = raw.split('/').collect();
    if names.len() > 8 || !names.iter().all(|n| is_plain_name(n)) {
        return Err(DocError::Refused);
    }
    Ok(names.iter().map(|n| n.to_string()).collect())
}

/// The parts a link's text names, in order. Each part is `.`, `..` or a plain name. Anything
/// else is refused, and so is an absolute text, because it starts with an empty part.
pub fn parse_link(text: &[u8]) -> Result<Vec<String>, DocError> {
    let text = std::str::from_utf8(text).map_err(|_| DocError::Refused)?;
    text.split('/')
        .map(|p| {
            if p == "." || p == ".." || is_plain_name(p) {
                Ok(p.to_string())
            } else {
                Err(DocError::Refused)
            }
        })
        .collect()
}
