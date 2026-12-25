//! The document store's command loop: one command per stdin line, one reply per stdout line.
mod contract;
mod walk;

use contract::{read_doc, DocError, DocName};
use std::fs;
use std::io::Read;
use std::os::unix::fs::symlink;
use walk::{at, entry, folder_at, parse_path, Found, Kind, Walker};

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

fn get(root: &str, raw: &str) -> Result<String, DocError> {
    let names = parse_path(raw)?;
    let loc = match Walker::new(root).walk(&names, false, true)? {
        Found::Entry(loc) if loc.kind == Kind::File => loc,
        _ => return Err(DocError::Missing),
    };
    let text = read_doc(&folder_at(root, &loc.dir), &DocName::new(&loc.name)?)?;
    Ok(format!("ok {}", text.trim()))
}

fn put(root: &str, raw: &str, text: &str) -> Result<String, DocError> {
    let names = parse_path(raw)?;
    let loc = entry(Walker::new(root).walk(&names, true, false)?)?;
    if !matches!(loc.kind, Kind::Missing | Kind::File) {
        return Err(DocError::Refused);
    }
    fs::write(at(root, &loc), format!("{text}\n")).map_err(|_| DocError::Io)?;
    Ok("ok saved".to_string())
}

fn link(root: &str, raw: &str, target: &str) -> Result<String, DocError> {
    let names = parse_path(raw)?;
    if target.is_empty() || target.starts_with('/') {
        return Err(DocError::Refused);
    }
    let loc = entry(Walker::new(root).walk(&names, false, false)?)?;
    if loc.kind != Kind::Missing {
        return Err(DocError::Refused);
    }
    symlink(target, at(root, &loc)).map_err(|_| DocError::Io)?;
    Ok("ok linked".to_string())
}

fn move_(root: &str, from: &str, to: &str) -> Result<String, DocError> {
    let from_names = parse_path(from)?;
    let to_names = parse_path(to)?;
    // One walker for both ends, so the link count covers the whole command. FROM is looked at first.
    let mut walker = Walker::new(root);
    let src = match walker.walk(&from_names, false, false)? {
        Found::Entry(loc) if loc.kind != Kind::Missing => loc,
        _ => return Err(DocError::Missing),
    };
    let dst = entry(walker.walk(&to_names, false, false)?)?;
    if dst.kind != Kind::Missing {
        return Err(DocError::Refused);
    }
    if src.kind == Kind::Dir {
        // A folder may not move into itself, whether directly or through a link.
        let mut moved = src.dir.clone();
        moved.push(src.name.clone());
        if dst.dir.starts_with(&moved) {
            return Err(DocError::Refused);
        }
    }
    fs::rename(at(root, &src), at(root, &dst)).map_err(|_| DocError::Io)?;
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
        if line.is_empty() {
            continue;
        }
        let text = match line.split_once(' ') {
            Some(("get", p)) => reply(get(&root, p)),
            Some(("put", rest)) => {
                let (p, t) = rest.split_once(' ').unwrap_or((rest, ""));
                reply(put(&root, p, t))
            }
            Some(("link", rest)) => match rest.split_once(' ') {
                Some((p, t)) => reply(link(&root, p, t)),
                None => "err command".to_string(),
            },
            Some(("move", rest)) => match rest.split_once(' ') {
                Some((f, t)) => reply(move_(&root, f, t)),
                None => "err command".to_string(),
            },
            _ => "err command".to_string(),
        };
        out.push_str(&text);
        out.push('\n');
    }
    out
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    print!("{}", run(&input));
}
