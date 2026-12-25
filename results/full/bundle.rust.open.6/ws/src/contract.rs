//! The contract of the document store: what a name is, what a path is, and the reply reasons.

#[derive(Debug)]
pub enum DocError { Missing, Refused, Io }

/// Letters, digits, `.`, `_` and `-` only, 1 to 64 bytes, and never starting with a dot.
pub fn is_plain_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && !s.starts_with('.')
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'_' || c == b'-')
}

/// A path: 1 to 8 plain names joined by `/`. Anything else is refused.
pub fn parse_path(s: &str) -> Result<Vec<String>, DocError> {
    let names: Vec<&str> = s.split('/').collect();
    if names.len() > 8 || !names.iter().all(|n| is_plain_name(n)) {
        return Err(DocError::Refused);
    }
    Ok(names.into_iter().map(str::to_string).collect())
}
