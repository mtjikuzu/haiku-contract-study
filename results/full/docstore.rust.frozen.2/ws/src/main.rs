//! The document store's command loop: one command per stdin line, one reply per stdout line.
mod contract;

use contract::{read_doc, DocError, DocName};
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Read, Write};

/// Folders allowed above a document: `a/b/c/d/doc.txt` is the deepest path.
const MAX_FOLDERS: usize = 4;

fn reason(e: DocError) -> &'static str {
    match e {
        DocError::Missing => "missing",
        DocError::Refused => "refused",
        DocError::Io => "io",
    }
}

/// Split a client path into its folders and its document name.
/// Old Windows clients send `\` for `/`, and some put `./` in front; both are accepted.
/// Every component must be a plain name, so `..`, empty parts and absolute paths are refused.
fn parse_path(raw: &str) -> Result<(Vec<DocName>, DocName), DocError> {
    let slashed = raw.replace('\\', "/");
    let path = slashed.strip_prefix("./").unwrap_or(&slashed);
    let parts: Vec<&str> = path.split('/').collect();
    if parts.len() > MAX_FOLDERS + 1 { return Err(DocError::Refused); }
    let mut names = parts.into_iter().map(DocName::new).collect::<Result<Vec<_>, _>>()?;
    let name = names.pop().ok_or(DocError::Refused)?;
    Ok((names, name))
}

/// Walk the existing folders for a read. A symlink anywhere on the way is refused, never followed.
/// A folder that does not exist means the document is missing.
fn folder_for_get(root: &str, folders: &[DocName]) -> Result<String, DocError> {
    let mut cur = root.to_string();
    for f in folders {
        cur = format!("{cur}/{}", f.as_str());
        let st = fs::symlink_metadata(&cur).map_err(|e| match e.kind() {
            ErrorKind::NotFound => DocError::Missing,
            _ => DocError::Io,
        })?;
        if st.file_type().is_symlink() { return Err(DocError::Refused); }
        if !st.is_dir() { return Err(DocError::Missing); }
    }
    Ok(cur)
}

/// Find or create the folders for a write. Nothing is created until the whole existing part of
/// the path has been checked, so a refused path leaves no new folders behind.
fn folder_for_put(root: &str, folders: &[DocName]) -> Result<String, DocError> {
    let mut cur = root.to_string();
    let mut creating = false;
    for f in folders {
        cur = format!("{cur}/{}", f.as_str());
        if !creating {
            match fs::symlink_metadata(&cur) {
                Ok(st) if st.file_type().is_symlink() => return Err(DocError::Refused),
                Ok(st) if st.is_dir() => {}
                Ok(_) => return Err(DocError::Io),
                Err(e) if e.kind() == ErrorKind::NotFound => creating = true,
                Err(_) => return Err(DocError::Io),
            }
        }
        if creating { fs::create_dir(&cur).map_err(|_| DocError::Io)?; }
    }
    Ok(cur)
}

fn get(root: &str, raw: &str) -> String {
    let result = parse_path(raw).and_then(|(folders, name)| {
        let dir = folder_for_get(root, &folders)?;
        read_doc(&dir, &name)
    });
    match result {
        Ok(text) => format!("ok {}", text.trim()),
        Err(e) => format!("err {}", reason(e)),
    }
}

/// Write `text` plus a newline as the document `name` in `dir`, replacing any older version.
/// The text goes to a temporary file that is renamed into place, so a reader never sees half of it.
fn write_doc(dir: &str, name: &DocName, text: &str) -> Result<(), DocError> {
    let target = format!("{dir}/{}", name.as_str());
    match fs::symlink_metadata(&target) {
        Ok(st) if st.file_type().is_symlink() => return Err(DocError::Refused),
        Ok(st) if st.is_dir() => return Err(DocError::Io),
        Ok(_) => {}
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(_) => return Err(DocError::Io),
    }
    // Names starting with a dot are never valid documents, so this temporary cannot clash with one.
    let tmp = format!("{dir}/.put-{}.tmp", std::process::id());
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|_| DocError::Io)?;
    let written = file
        .write_all(format!("{text}\n").as_bytes())
        .and_then(|_| file.sync_all());
    if written.is_err() || fs::rename(&tmp, &target).is_err() {
        let _ = fs::remove_file(&tmp);
        return Err(DocError::Io);
    }
    Ok(())
}

/// `put PATH TEXT`: the path ends at the first space, and TEXT is everything after it.
fn put(root: &str, raw: &str) -> String {
    let Some((path, text)) = raw.split_once(' ') else { return "err command".to_string() };
    let result = parse_path(path).and_then(|(folders, name)| {
        let dir = folder_for_put(root, &folders)?;
        write_doc(&dir, &name, text)
    });
    match result {
        Ok(()) => "ok saved".to_string(),
        Err(e) => format!("err {}", reason(e)),
    }
}

fn run(input: &str) -> String {
    let mut root = ".".to_string();
    let mut out = String::new();
    for line in input.lines() {
        if let Some(r) = line.strip_prefix("root ") {
            root = r.to_string();
        } else if let Some(raw) = line.strip_prefix("get ") {
            out.push_str(&get(&root, raw));
            out.push('\n');
        } else if let Some(raw) = line.strip_prefix("put ") {
            out.push_str(&put(&root, raw));
            out.push('\n');
        } else if !line.is_empty() {
            out.push_str("err command\n");
        }
    }
    out
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    print!("{}", run(&input));
}
