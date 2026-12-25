//! The document store's command loop: one command per stdin line, one reply per stdout line.
mod contract;

use contract::{read_doc, DocError, DocName};
use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Read, Write};

/// Most symlinks one command may follow.
const MAX_LINKS: usize = 8;
/// Most names one command path may have.
const MAX_PATH_NAMES: usize = 8;

fn reason(e: DocError) -> &'static str {
    match e {
        DocError::Missing => "missing",
        DocError::Refused => "refused",
        DocError::Io => "io",
    }
}

/// One step of a walk: a name, `.` or `..`.
enum Step {
    /// A name. The flag is true when the name was typed in the command, the only names that may be created.
    Name(String, bool),
    Here,
    Up,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Dir,
    File,
    Link,
    Other,
    Missing,
}

/// Where a walk ended. `dir` is the real folder that holds the entry, as names from the store root.
/// `name` is the entry's own name; a walk that ends at `.` or `..` has none.
struct Found {
    dir: Vec<String>,
    name: Option<String>,
    kind: Kind,
}

fn folder_path(root: &str, dir: &[String]) -> String {
    let mut p = root.to_string();
    for d in dir {
        p.push('/');
        p.push_str(d);
    }
    p
}

fn entry_path(root: &str, dir: &[String], name: &str) -> String {
    format!("{}/{name}", folder_path(root, dir))
}

fn name_step(s: &str, typed: bool) -> Result<Step, DocError> {
    Ok(Step::Name(DocName::new(s)?.as_str().to_string(), typed))
}

/// Split a command path into steps. It must have 1 to 8 names, each following the naming rules.
fn command_steps(path: &str) -> Result<Vec<Step>, DocError> {
    let names: Vec<&str> = path.split('/').collect();
    if names.len() > MAX_PATH_NAMES {
        return Err(DocError::Refused);
    }
    names.into_iter().map(|n| name_step(n, true)).collect()
}

/// Split a link's text into steps. Any part that is not `.`, `..` or a name refuses the link.
fn link_steps(text: &str) -> Result<Vec<Step>, DocError> {
    text.split('/')
        .map(|part| match part {
            "." => Ok(Step::Here),
            ".." => Ok(Step::Up),
            _ => name_step(part, false),
        })
        .collect()
}

/// Walk `steps` from the store root, the way `cd -P` would.
///
/// Only real folders are ever entered, so the walk never leaves the store: `..` pops the folder
/// stack, and at the store root it is refused. A link in the middle of the path is always followed;
/// a link at the end is followed only when `follow_last` is set. Missing names typed in the command
/// become folders when `create` is set and they are in the middle of the path.
fn walk(root: &str, steps: Vec<Step>, follow_last: bool, create: bool) -> Result<Found, DocError> {
    let mut queue: VecDeque<Step> = steps.into();
    let mut dir: Vec<String> = Vec::new();
    let mut links = 0;
    while let Some(step) = queue.pop_front() {
        let last = queue.is_empty();
        let (name, typed) = match step {
            Step::Here => {
                if last {
                    return Ok(Found { dir, name: None, kind: Kind::Dir });
                }
                continue;
            }
            Step::Up => {
                if dir.pop().is_none() {
                    return Err(DocError::Refused); // would leave the store
                }
                if last {
                    return Ok(Found { dir, name: None, kind: Kind::Dir });
                }
                continue;
            }
            Step::Name(name, typed) => (name, typed),
        };
        let at = entry_path(root, &dir, &name);
        let kind = match fs::symlink_metadata(&at) {
            Ok(md) => {
                let ft = md.file_type();
                if ft.is_symlink() {
                    Kind::Link
                } else if ft.is_dir() {
                    Kind::Dir
                } else if ft.is_file() {
                    Kind::File
                } else {
                    Kind::Other
                }
            }
            Err(e) if e.kind() == ErrorKind::NotFound => {
                if create && typed && !last {
                    fs::create_dir(&at).map_err(|_| DocError::Io)?;
                    Kind::Dir
                } else {
                    Kind::Missing
                }
            }
            Err(_) => return Err(DocError::Io),
        };
        match kind {
            Kind::Link if last && !follow_last => {
                return Ok(Found { dir, name: Some(name), kind });
            }
            Kind::Link => {
                links += 1;
                if links > MAX_LINKS {
                    return Err(DocError::Refused);
                }
                let target = fs::read_link(&at).map_err(|_| DocError::Io)?;
                let text = target.to_str().ok_or(DocError::Refused)?;
                // The link's text is walked next, in place of the link.
                for step in link_steps(text)?.into_iter().rev() {
                    queue.push_front(step);
                }
            }
            Kind::Dir if !last => dir.push(name),
            _ if last => return Ok(Found { dir, name: Some(name), kind }),
            _ => return Err(DocError::Missing), // not a folder in the middle of the path
        }
    }
    Ok(Found { dir, name: None, kind: Kind::Dir })
}

/// Read the document at `path`, following links.
fn get(root: &str, path: &str) -> Result<String, DocError> {
    let found = walk(root, command_steps(path)?, true, false)?;
    match (found.kind, found.name) {
        (Kind::File, Some(name)) => {
            let text = read_doc(&folder_path(root, &found.dir), &DocName::new(&name)?)?;
            Ok(format!("ok {}", text.trim()))
        }
        _ => Err(DocError::Missing),
    }
}

/// Write `content` as the file `name` in `folder`. The file is replaced through a temporary file and a
/// rename, so a hard link to something outside the store is never written through.
fn write_doc(folder: &str, name: &str, content: &str) -> Result<(), DocError> {
    let mut n = 0u32;
    let tmp = loop {
        let candidate = format!("{folder}/.put-{}-{n}.tmp", std::process::id());
        match OpenOptions::new().write(true).create_new(true).open(&candidate) {
            Ok(mut f) => {
                let written = f.write_all(content.as_bytes());
                drop(f);
                if written.is_err() {
                    let _ = fs::remove_file(&candidate);
                    return Err(DocError::Io);
                }
                break candidate;
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists && n < 100 => n += 1,
            Err(_) => return Err(DocError::Io),
        }
    };
    fs::rename(&tmp, format!("{folder}/{name}")).map_err(|_| {
        let _ = fs::remove_file(&tmp);
        DocError::Io
    })
}

/// Save `text` and a newline as the document at `path`. Folders in the path are created.
fn put(root: &str, path: &str, text: &str) -> Result<String, DocError> {
    let found = walk(root, command_steps(path)?, false, true)?;
    match found.kind {
        Kind::Missing | Kind::File => {}
        _ => return Err(DocError::Refused), // a link or a folder already has the name
    }
    let name = found.name.ok_or(DocError::Refused)?;
    write_doc(&folder_path(root, &found.dir), &name, &format!("{text}\n"))?;
    Ok("ok saved".to_string())
}

/// Make `path` a symlink holding `target`. No folders are created.
fn link(root: &str, path: &str, target: &str) -> Result<String, DocError> {
    let steps = command_steps(path)?;
    if target.is_empty() || target.starts_with('/') {
        return Err(DocError::Refused);
    }
    let found = walk(root, steps, false, false)?;
    if found.kind != Kind::Missing {
        return Err(DocError::Refused); // the name is already taken
    }
    let name = found.name.ok_or(DocError::Refused)?;
    std::os::unix::fs::symlink(target, entry_path(root, &found.dir, &name)).map_err(|_| DocError::Io)?;
    Ok("ok linked".to_string())
}

/// Rename whatever is at `from` to `to`. A link is moved as itself; a folder cannot move into itself.
fn move_entry(root: &str, from: &str, to: &str) -> Result<String, DocError> {
    let from_steps = command_steps(from)?;
    let to_steps = command_steps(to)?;
    let src = walk(root, from_steps, false, false)?;
    if src.kind == Kind::Missing {
        return Err(DocError::Missing);
    }
    let src_name = src.name.clone().ok_or(DocError::Refused)?;
    let dst = walk(root, to_steps, false, false)?;
    let dst_name = dst.name.clone().ok_or(DocError::Refused)?;
    if dst.kind != Kind::Missing {
        return Err(DocError::Refused);
    }
    if src.kind == Kind::Dir {
        let mut src_path = src.dir.clone();
        src_path.push(src_name.clone());
        if dst.dir.starts_with(&src_path) {
            return Err(DocError::Refused);
        }
    }
    fs::rename(entry_path(root, &src.dir, &src_name), entry_path(root, &dst.dir, &dst_name))
        .map_err(|_| DocError::Io)?;
    Ok("ok moved".to_string())
}

/// Run one document command. `None` means the line is not a command.
fn command(root: &str, line: &str) -> Option<Result<String, DocError>> {
    if let Some(path) = line.strip_prefix("get ") {
        return Some(get(root, path));
    }
    if let Some(rest) = line.strip_prefix("put ") {
        let (path, text) = rest.split_once(' ')?;
        return Some(put(root, path, text));
    }
    if let Some(rest) = line.strip_prefix("link ") {
        let (path, target) = rest.split_once(' ')?;
        return Some(link(root, path, target));
    }
    if let Some(rest) = line.strip_prefix("move ") {
        let (from, to) = rest.split_once(' ')?;
        return Some(move_entry(root, from, to));
    }
    None
}

fn run(input: &str) -> String {
    let mut root = ".".to_string();
    let mut out = String::new();
    for line in input.lines() {
        if let Some(r) = line.strip_prefix("root ") {
            root = r.to_string();
        } else if line.is_empty() {
            continue;
        } else {
            match command(&root, line) {
                Some(Ok(reply)) => out.push_str(&reply),
                Some(Err(e)) => out.push_str(&format!("err {}", reason(e))),
                None => out.push_str("err command"),
            }
            out.push('\n');
        }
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
