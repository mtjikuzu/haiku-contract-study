//! The contract of the document store: what a name is, what a path is, and what a link's text may say.

#[derive(Debug)]
pub enum DocError { Missing, Refused, Io }

/// Letters, digits, `.`, `_` and `-` only, 1 to 64 bytes, and never starting with a dot.
pub fn is_plain_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && !s.starts_with('.')
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'_' || c == b'-')
}

/// One step of a walk: stay here, go to the parent, or enter a folder called `name`.
#[derive(Debug, Clone, PartialEq)]
pub enum Part { Here, Up, Name(String) }

/// A path from a customer: 1 to 8 plain names, joined by `/`.
pub struct DocPath(Vec<String>);

impl DocPath {
    /// Turn untrusted text into a `DocPath`, or refuse it.
    pub fn parse(s: &str) -> Result<DocPath, DocError> {
        let names: Vec<String> = s.split('/').map(String::from).collect();
        if names.len() > 8 || !names.iter().all(|n| is_plain_name(n)) { return Err(DocError::Refused); }
        Ok(DocPath(names))
    }

    /// The folder names before the last one.
    pub fn dirs(&self) -> Vec<Part> {
        self.0[..self.0.len() - 1].iter().map(|n| Part::Name(n.clone())).collect()
    }

    /// The last name: the document, link or folder that the path ends at.
    pub fn leaf(&self) -> &str { self.0.last().map_or("", String::as_str) }
}

/// Split the text of a link into its parts. Each part must be `.`, `..` or a plain name.
pub fn parse_link(text: &str) -> Result<Vec<Part>, DocError> {
    text.split('/')
        .map(|p| match p {
            "." => Ok(Part::Here),
            ".." => Ok(Part::Up),
            _ if is_plain_name(p) => Ok(Part::Name(p.to_string())),
            _ => Err(DocError::Refused),
        })
        .collect()
}
