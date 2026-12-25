//! The document store's command loop: one command per stdin line, one reply per stdout line.
mod contract;
mod store;

use contract::{parse_path, DocError};
use std::io::Read;

fn reason(e: DocError) -> String {
    match e {
        DocError::Missing => "err missing",
        DocError::Refused => "err refused",
        DocError::Io => "err io",
    }
    .to_string()
}

/// Run one command's result as its reply.
fn reply<T>(r: Result<T, DocError>, ok: impl FnOnce(T) -> String) -> String {
    match r {
        Ok(v) => ok(v),
        Err(e) => reason(e),
    }
}

fn get(root: &str, arg: &str) -> String {
    match parse_path(arg) {
        Ok(path) => reply(store::get(root, &path), |text| format!("ok {}", text.trim())),
        Err(e) => reason(e),
    }
}

fn put(root: &str, arg: &str) -> Option<String> {
    let (path, text) = arg.split_once(' ')?;
    Some(match parse_path(path) {
        Ok(path) => reply(store::put(root, &path, text), |_| "ok saved".to_string()),
        Err(e) => reason(e),
    })
}

fn link(root: &str, arg: &str) -> Option<String> {
    let (path, target) = arg.split_once(' ')?;
    Some(match parse_path(path) {
        Ok(path) => reply(store::link(root, &path, target), |_| "ok linked".to_string()),
        Err(e) => reason(e),
    })
}

fn move_entry(root: &str, arg: &str) -> Option<String> {
    let (from, to) = arg.split_once(' ')?;
    let from = parse_path(from);
    let to = parse_path(to);
    Some(match (from, to) {
        (Ok(from), Ok(to)) => reply(store::move_entry(root, &from, &to), |_| "ok moved".to_string()),
        (Err(e), _) | (_, Err(e)) => reason(e),
    })
}

/// The reply to one command, or `None` when the line does not have the command's shape.
fn dispatch(root: &str, line: &str) -> Option<String> {
    if let Some(arg) = line.strip_prefix("get ") {
        Some(get(root, arg))
    } else if let Some(arg) = line.strip_prefix("put ") {
        put(root, arg)
    } else if let Some(arg) = line.strip_prefix("link ") {
        link(root, arg)
    } else if let Some(arg) = line.strip_prefix("move ") {
        move_entry(root, arg)
    } else {
        None
    }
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
        out.push_str(&dispatch(&root, line).unwrap_or_else(|| "err command".to_string()));
        out.push('\n');
    }
    out
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    print!("{}", run(&input));
}
