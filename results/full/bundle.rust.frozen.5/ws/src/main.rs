//! The document store's command loop: one command per stdin line, one reply per stdout line.
mod contract;
mod walk;

use contract::DocError;
use std::fs;
use std::io::{ErrorKind, Read};
use std::os::unix::fs::symlink;
use std::path::Path;
use walk::{parse_path, Tail, Walk};

fn reason(e: DocError) -> &'static str {
    match e {
        DocError::Missing => "missing",
        DocError::Refused => "refused",
        DocError::Io => "io",
    }
}

fn reply(r: Result<String, DocError>) -> String {
    match r {
        Ok(s) => s,
        Err(e) => format!("err {}", reason(e)),
    }
}

/// What is at `p`, without following a link. `None` when nothing is there.
fn lstat(p: &Path) -> Result<Option<fs::Metadata>, DocError> {
    match fs::symlink_metadata(p) {
        Ok(md) => Ok(Some(md)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(_) => Err(DocError::Io),
    }
}

fn get(root: &str, raw: &str) -> Result<String, DocError> {
    let names = parse_path(raw)?;
    let mut walk = Walk::new(root);
    let at = walk.locate(&names, Tail::Follow, false)?;
    let full = walk.full(&at);
    let md = lstat(&full)?.ok_or(DocError::Missing)?;
    if md.file_type().is_symlink() {
        return Err(DocError::Refused);
    }
    if !md.is_file() {
        return Err(DocError::Missing);
    }
    let text = fs::read_to_string(&full).map_err(|_| DocError::Io)?;
    Ok(format!("ok {}", text.trim()))
}

fn put(root: &str, raw: &str, text: &str) -> Result<String, DocError> {
    let names = parse_path(raw)?;
    let (last, dirs) = names.split_last().ok_or(DocError::Refused)?;
    let mut walk = Walk::new(root);
    let at = walk.locate(dirs, Tail::Folder, true)?;
    let full = walk.full(&at).join(last);
    // Only a plain file may be replaced: a link or a folder with the name is refused.
    if let Some(md) = lstat(&full)? {
        if !md.file_type().is_file() {
            return Err(DocError::Refused);
        }
    }
    fs::write(&full, format!("{text}\n")).map_err(|_| DocError::Io)?;
    Ok("ok saved".to_string())
}

fn link(root: &str, raw: &str, target: &str) -> Result<String, DocError> {
    let names = parse_path(raw)?;
    if target.is_empty() || target.starts_with('/') {
        return Err(DocError::Refused);
    }
    let (last, dirs) = names.split_last().ok_or(DocError::Refused)?;
    let mut walk = Walk::new(root);
    let at = walk.locate(dirs, Tail::Folder, false)?;
    let full = walk.full(&at).join(last);
    if lstat(&full)?.is_some() {
        return Err(DocError::Refused);
    }
    symlink(target, &full).map_err(|_| DocError::Io)?;
    Ok("ok linked".to_string())
}

fn move_entry(root: &str, from_raw: &str, to_raw: &str) -> Result<String, DocError> {
    let from = parse_path(from_raw)?;
    let to = parse_path(to_raw)?;
    let mut walk = Walk::new(root);
    let from_at = walk.locate(&from, Tail::Keep, false)?;
    let from_full = walk.full(&from_at);
    let from_md = lstat(&from_full)?.ok_or(DocError::Missing)?;
    let to_at = walk.locate(&to, Tail::Keep, false)?;
    let to_full = walk.full(&to_at);
    // A folder may not move into itself: the destination must not lie inside the source.
    if from_md.is_dir() && to_at.starts_with(&from_at) {
        return Err(DocError::Refused);
    }
    if lstat(&to_full)?.is_some() {
        return Err(DocError::Refused);
    }
    fs::rename(&from_full, &to_full).map_err(|_| DocError::Io)?;
    Ok("ok moved".to_string())
}

fn run(input: &str) -> String {
    let mut root = ".".to_string();
    let mut out = String::new();
    for line in input.lines() {
        if let Some(r) = line.strip_prefix("root ") {
            root = r.to_string();
            continue;
        }
        let text = if let Some(raw) = line.strip_prefix("get ") {
            reply(get(&root, raw))
        } else if let Some(args) = line.strip_prefix("put ") {
            match args.split_once(' ') {
                Some((raw, text)) => reply(put(&root, raw, text)),
                None => "err command".to_string(),
            }
        } else if let Some(args) = line.strip_prefix("link ") {
            match args.split_once(' ') {
                Some((raw, target)) => reply(link(&root, raw, target)),
                None => "err command".to_string(),
            }
        } else if let Some(args) = line.strip_prefix("move ") {
            match args.split_once(' ') {
                Some((from, to)) => reply(move_entry(&root, from, to)),
                None => "err command".to_string(),
            }
        } else if line.is_empty() {
            continue;
        } else {
            "err command".to_string()
        };
        out.push_str(&text);
        out.push('\n');
    }
    out
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() {
        std::process::exit(1);
    }
    print!("{}", run(&input));
}
