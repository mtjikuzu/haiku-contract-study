//! The contract of the document store: what a name is, what a path is, and what a link may say.

#[derive(Debug, PartialEq)]
pub enum DocError { Missing, Refused, Io }

/// A path has at most this many names.
pub const MAX_NAMES: usize = 8;

/// Letters, digits, `.`, `_` and `-` only, 1 to 64 bytes, and never starting with a dot.
pub fn is_plain_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && !s.starts_with('.')
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'_' || c == b'-')
}

/// A path from a command: 1 to 8 plain names joined by `/`. Anything else is refused.
pub fn parse_path(s: &str) -> Result<Vec<String>, DocError> {
    let names: Vec<&str> = s.split('/').collect();
    if names.len() > MAX_NAMES || !names.iter().all(|n| is_plain_name(n)) {
        return Err(DocError::Refused);
    }
    Ok(names.into_iter().map(String::from).collect())
}

/// One part of a link's text.
#[derive(Debug, PartialEq)]
pub enum Part { Here, Up, Name(String) }

/// Split a link's text into parts. Every part must be `.`, `..` or a plain name; otherwise the
/// whole link is refused. An absolute text starts with an empty part, so it is refused too.
pub fn parse_link_text(s: &str) -> Result<Vec<Part>, DocError> {
    s.split('/')
        .map(|p| match p {
            "." => Ok(Part::Here),
            ".." => Ok(Part::Up),
            n if is_plain_name(n) => Ok(Part::Name(n.to_string())),
            _ => Err(DocError::Refused),
        })
        .collect()
}
