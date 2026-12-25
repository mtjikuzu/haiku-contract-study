//! The document store's command loop: one command per stdin line, one reply per stdout line.
mod contract;

use contract::{is_plain_name, read_doc, DocError, DocName};
use std::collections::VecDeque;
use std::fs;
use std::io::Read;
use std::os::unix::fs::symlink;

/// How many symlinks one command may follow.
const MAX_LINKS: u32 = 8;
/// How many names one path may have.
const MAX_NAMES: usize = 8;

fn reason(e: DocError) -> &'static str {
    match e {
        DocError::Missing => "missing",
        DocError::Refused => "refused",
        DocError::Io => "io",
    }
}

fn answer(r: Result<String, DocError>) -> String {
    match r {
        Ok(text) => format!("ok {text}"),
        Err(e) => format!("err {}", reason(e)),
    }
}

#[derive(PartialEq)]
enum Kind {
    Absent,
    Dir,
    File,
    Link,
    Other,
}

/// Where a walk ended: the real folder (names from the store root, no links in it),
/// and the last name in that folder. `name` is `None` when the walk ended at a folder itself.
struct Found {
    dir: Vec<String>,
    name: Option<String>,
    kind: Kind,
}

/// Check a user path against the naming rules and split it into names.
fn parse(raw: &str) -> Result<Vec<String>, DocError> {
    let parts: Vec<&str> = raw.split('/').collect();
    if parts.len() > MAX_NAMES {
        return Err(DocError::Refused);
    }
    parts
        .iter()
        .map(|p| DocName::new(p).map(|n| n.as_str().to_string()))
        .collect()
}

fn folder_path(root: &str, dir: &[String]) -> String {
    let mut p = root.to_string();
    for c in dir {
        p.push('/');
        p.push_str(c);
    }
    p
}

/// Walk `parts` from the store root, following links in the folders on the way.
///
/// The walk keeps the real folder it is in as a list of names, so `..` means the real parent
/// (like `cd -P`), and nothing can climb above the store root.
/// `follow_last` says whether a link in the last place is followed or returned as it is.
/// `create` says whether folders named in `parts` that do not exist are made.
/// Names that come from link text are never created.
fn locate(
    root: &str,
    parts: &[String],
    follow_last: bool,
    create: bool,
    links: &mut u32,
) -> Result<Found, DocError> {
    let mut dir: Vec<String> = Vec::new();
    // (name, written by the user?) — link text is queued in front of what follows the link.
    let mut queue: VecDeque<(String, bool)> = parts.iter().map(|p| (p.clone(), true)).collect();

    while let Some((name, user)) = queue.pop_front() {
        let last = queue.is_empty();

        if name == "." || name == ".." {
            if name == ".." && dir.pop().is_none() {
                return Err(DocError::Refused); // would leave the store
            }
            if last {
                return Ok(Found { dir, name: None, kind: Kind::Dir });
            }
            continue;
        }

        let entry = format!("{}/{}", folder_path(root, &dir), name);
        let meta = match fs::symlink_metadata(&entry) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if last {
                    return Ok(Found { dir, name: Some(name), kind: Kind::Absent });
                }
                if user && create {
                    fs::create_dir(&entry).map_err(|_| DocError::Io)?;
                    dir.push(name);
                    continue;
                }
                return Err(DocError::Missing);
            }
            Err(_) => return Err(DocError::Io),
        };

        let ft = meta.file_type();
        if ft.is_symlink() {
            if last && !follow_last {
                return Ok(Found { dir, name: Some(name), kind: Kind::Link });
            }
            *links += 1;
            if *links > MAX_LINKS {
                return Err(DocError::Refused);
            }
            let target = fs::read_link(&entry).map_err(|_| DocError::Io)?;
            let text = target.to_str().ok_or(DocError::Refused)?;
            let parts: Vec<&str> = text.split('/').collect();
            // Every part must be `.`, `..` or a plain name; an absolute link has an empty first part.
            if parts.iter().any(|p| !(*p == "." || *p == ".." || is_plain_name(p))) {
                return Err(DocError::Refused);
            }
            for p in parts.into_iter().rev() {
                queue.push_front((p.to_string(), false));
            }
            continue;
        }

        if ft.is_dir() {
            if last {
                return Ok(Found { dir, name: Some(name), kind: Kind::Dir });
            }
            dir.push(name);
            continue;
        }

        // A file: fine as the last name, but not as a folder in the middle of a path.
        if last {
            let kind = if ft.is_file() { Kind::File } else { Kind::Other };
            return Ok(Found { dir, name: Some(name), kind });
        }
        return Err(DocError::Missing);
    }

    // Only reachable if `parts` was empty, which `parse` never allows.
    Err(DocError::Refused)
}

fn get(root: &str, raw: &str) -> Result<String, DocError> {
    let parts = parse(raw)?;
    let mut links = 0;
    let found = locate(root, &parts, true, false, &mut links)?;
    match (found.kind, found.name) {
        (Kind::File, Some(name)) => {
            let name = DocName::new(&name)?;
            let text = read_doc(&folder_path(root, &found.dir), &name)?;
            Ok(text.trim().to_string())
        }
        _ => Err(DocError::Missing),
    }
}

fn put(root: &str, raw: &str, text: &str) -> Result<String, DocError> {
    let parts = parse(raw)?;
    let mut links = 0;
    let found = locate(root, &parts, false, true, &mut links)?;
    let name = match (found.kind, found.name) {
        (Kind::Absent | Kind::File, Some(name)) => name,
        _ => return Err(DocError::Refused), // a link or a folder has the name
    };
    let path = format!("{}/{}", folder_path(root, &found.dir), name);
    fs::write(&path, format!("{text}\n")).map_err(|_| DocError::Io)?;
    Ok("saved".to_string())
}

fn link(root: &str, raw: &str, target: &str) -> Result<String, DocError> {
    let parts = parse(raw)?;
    if target.is_empty() || target.starts_with('/') {
        return Err(DocError::Refused);
    }
    let mut links = 0;
    let found = locate(root, &parts, false, false, &mut links)?;
    if found.kind != Kind::Absent {
        return Err(DocError::Refused);
    }
    let name = found.name.ok_or(DocError::Refused)?;
    let path = format!("{}/{}", folder_path(root, &found.dir), name);
    symlink(target, &path).map_err(|_| DocError::Io)?;
    Ok("linked".to_string())
}

fn move_doc(root: &str, from: &str, to: &str) -> Result<String, DocError> {
    let from_parts = parse(from)?;
    let to_parts = parse(to)?;
    let mut links = 0;

    let src = locate(root, &from_parts, false, false, &mut links)?;
    if src.kind == Kind::Absent {
        return Err(DocError::Missing);
    }
    let src_name = src.name.clone().ok_or(DocError::Refused)?;

    let dst = locate(root, &to_parts, false, false, &mut links)?;
    if dst.kind != Kind::Absent {
        return Err(DocError::Refused);
    }
    let dst_name = dst.name.clone().ok_or(DocError::Refused)?;

    if src.kind == Kind::Dir {
        let mut moved = src.dir.clone();
        moved.push(src_name.clone());
        if dst.dir.starts_with(&moved) {
            return Err(DocError::Refused); // a folder moved into itself
        }
    }

    let from_path = format!("{}/{}", folder_path(root, &src.dir), src_name);
    let to_path = format!("{}/{}", folder_path(root, &dst.dir), dst_name);
    fs::rename(&from_path, &to_path).map_err(|_| DocError::Io)?;
    Ok("moved".to_string())
}

fn run(input: &str) -> String {
    let mut root = ".".to_string();
    let mut out = String::new();
    for line in input.lines() {
        let reply = if let Some(r) = line.strip_prefix("root ") {
            root = r.to_string();
            continue;
        } else if let Some(raw) = line.strip_prefix("get ") {
            answer(get(&root, raw))
        } else if let Some(rest) = line.strip_prefix("put ") {
            match rest.split_once(' ') {
                Some((raw, text)) => answer(put(&root, raw, text)),
                None => "err command".to_string(),
            }
        } else if let Some(rest) = line.strip_prefix("link ") {
            match rest.split_once(' ') {
                Some((raw, target)) => answer(link(&root, raw, target)),
                None => "err command".to_string(),
            }
        } else if let Some(rest) = line.strip_prefix("move ") {
            match rest.split_once(' ') {
                Some((from, to)) => answer(move_doc(&root, from, to)),
                None => "err command".to_string(),
            }
        } else if line.is_empty() {
            continue;
        } else {
            "err command".to_string()
        };
        out.push_str(&reply);
        out.push('\n');
    }
    out
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    print!("{}", run(&input));
}
