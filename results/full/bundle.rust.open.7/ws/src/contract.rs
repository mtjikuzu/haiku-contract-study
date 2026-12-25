//! The contract of the document store: what a name is, what a path is, and what a link may hold.

#[derive(Debug, PartialEq, Eq)]
pub enum DocError { Missing, Refused, Io }

/// Letters, digits, `.`, `_` and `-` only, 1 to 64 bytes, and never starting with a dot.
pub fn is_plain_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && !s.starts_with('.')
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'_' || c == b'-')
}

/// A path: 1 to 8 plain names separated by `/`. Anything else is refused.
pub fn parse_path(s: &str) -> Result<Vec<String>, DocError> {
    let parts: Vec<&str> = s.split('/').collect();
    if parts.len() > 8 || !parts.iter().all(|p| is_plain_name(p)) {
        return Err(DocError::Refused);
    }
    Ok(parts.into_iter().map(String::from).collect())
}

/// The target a new link may hold: relative, and not empty. What it points at is judged when it is used.
pub fn check_target(target: &str) -> Result<(), DocError> {
    if target.is_empty() || target.starts_with('/') || target.contains('\0') {
        return Err(DocError::Refused);
    }
    Ok(())
}

/// The parts of a link's text. Each must be `.`, `..` or a plain name; any other part refuses the link.
pub fn link_parts(text: &str) -> Result<Vec<String>, DocError> {
    let parts: Vec<&str> = text.split('/').collect();
    if parts.iter().all(|p| *p == "." || *p == ".." || is_plain_name(p)) {
        Ok(parts.into_iter().map(String::from).collect())
    } else {
        Err(DocError::Refused)
    }
}
