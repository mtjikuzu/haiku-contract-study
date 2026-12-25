//! The contract of the document store: what a name is, what a path is, and what a link may say.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocError { Missing, Refused, Io }

/// A path has at most this many names.
pub const MAX_NAMES: usize = 8;
/// One command may follow at most this many links.
pub const MAX_LINKS: u32 = 8;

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
    if names.len() > MAX_NAMES || !names.iter().all(|n| is_plain_name(n)) {
        return Err(DocError::Refused);
    }
    Ok(names.into_iter().map(String::from).collect())
}

/// The target a `link` stores: relative, non-empty and without NUL bytes.
pub fn check_target(target: &str) -> Result<(), DocError> {
    if target.is_empty() || target.starts_with('/') || target.contains('\0') {
        return Err(DocError::Refused);
    }
    Ok(())
}

/// The parts of a link's text, each `.`, `..` or a plain name. Any other part refuses the link when it is used.
pub fn link_parts(text: &str) -> Result<Vec<String>, DocError> {
    if text.starts_with('/') {
        return Err(DocError::Refused);
    }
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
