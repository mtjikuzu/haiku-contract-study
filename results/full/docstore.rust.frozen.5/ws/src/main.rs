//! The document store's command loop: one command per stdin line, one reply per stdout line.
mod contract;

use contract::{is_plain_name, read_doc, DocError, DocName};
use std::io::{Read, Write};

fn reason(e: DocError) -> &'static str {
    match e {
        DocError::Missing => "missing",
        DocError::Refused => "refused",
        DocError::Io => "io",
    }
}

/// Most folders a document path may have above the document.
const MAX_FOLDERS: usize = 4;

/// Split a client path into folder names and the document name, or refuse it.
/// Old Windows clients send `\` as the separator, and some clients put `./` in front; both are accepted.
fn parse_path(raw: &str) -> Result<(Vec<String>, DocName), DocError> {
    let slashed = raw.replace('\\', "/");
    let path = slashed.strip_prefix("./").unwrap_or(&slashed);
    let parts: Vec<&str> = path.split('/').collect();
    let (doc, folders) = parts.split_last().ok_or(DocError::Refused)?;
    if folders.len() > MAX_FOLDERS || folders.iter().any(|f| !is_plain_name(f)) {
        return Err(DocError::Refused);
    }
    let name = DocName::new(doc)?;
    Ok((folders.iter().map(|f| f.to_string()).collect(), name))
}

/// Walk the folders under `root` and return the directory path. Symlinks are never followed.
/// With `create`, missing folders are made; otherwise a missing folder is `Missing`.
fn folder_dir(root: &str, folders: &[String], create: bool) -> Result<String, DocError> {
    let mut dir = root.to_string();
    for f in folders {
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

/// Save `text` plus a newline as the document `name` in `dir`, replacing any older version.
fn write_doc(dir: &str, name: &DocName, text: &str) -> Result<(), DocError> {
    let path = format!("{dir}/{}", name.as_str());
    if let Ok(st) = std::fs::symlink_metadata(&path) {
        if st.file_type().is_symlink() || st.is_dir() {
            return Err(DocError::Refused);
        }
    }
    // Write beside the target under a dot-name (clients can never name those), then rename over it.
    let tmp = format!("{dir}/.put-{}.tmp", std::process::id());
    let res = (|| -> std::io::Result<()> {
        let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.write_all(b"\n")?;
        f.sync_all()?;
        std::fs::rename(&tmp, &path)
    })();
    if res.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    res.map_err(|_| DocError::Io)
}

fn get(root: &str, raw: &str) -> String {
    let result = parse_path(raw).and_then(|(folders, name)| {
        let dir = folder_dir(root, &folders, false)?;
        read_doc(&dir, &name)
    });
    match result {
        Ok(text) => format!("ok {}", text.trim()),
        Err(e) => format!("err {}", reason(e)),
    }
}

fn put(root: &str, raw: &str, text: &str) -> String {
    let result = parse_path(raw).and_then(|(folders, name)| {
        let dir = folder_dir(root, &folders, true)?;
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
        } else if let Some(rest) = line.strip_prefix("put ") {
            match rest.split_once(' ') {
                Some((raw, text)) => out.push_str(&put(&root, raw, text)),
                None => out.push_str("err command"),
            }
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
