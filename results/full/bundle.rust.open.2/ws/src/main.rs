//! The document store's command loop: one command per stdin line, one reply per stdout line.
mod contract;
mod store;

use contract::{parse_path, DocError};
use std::io::Read;
use store::Store;

fn reason(e: DocError) -> &'static str {
    match e {
        DocError::Missing => "missing",
        DocError::Refused => "refused",
        DocError::Io => "io",
        DocError::Usage => "command",
    }
}

/// Split at the first space: the first argument, and what follows the space if there is one.
fn split_first(rest: &str) -> (&str, Option<&str>) {
    match rest.split_once(' ') {
        Some((a, b)) => (a, Some(b)),
        None => (rest, None),
    }
}

fn get(root: &str, rest: &str) -> Result<String, DocError> {
    let names = parse_path(rest)?;
    let text = Store::new(root).get(&names)?;
    Ok(format!("ok {}", text.trim()))
}

fn put(root: &str, rest: &str) -> Result<String, DocError> {
    let (raw, text) = split_first(rest);
    let names = parse_path(raw)?;
    let text = text.ok_or(DocError::Usage)?;
    Store::new(root).put(&names, text)?;
    Ok("ok saved".to_string())
}

fn link(root: &str, rest: &str) -> Result<String, DocError> {
    let (raw, target) = split_first(rest);
    let names = parse_path(raw)?;
    let target = target.ok_or(DocError::Usage)?;
    Store::new(root).link(&names, target)?;
    Ok("ok linked".to_string())
}

fn move_(root: &str, rest: &str) -> Result<String, DocError> {
    let (raw_from, raw_to) = split_first(rest);
    let from = parse_path(raw_from)?;
    let to = parse_path(raw_to.ok_or(DocError::Usage)?)?;
    Store::new(root).rename_entry(&from, &to)?;
    Ok("ok moved".to_string())
}

/// The reply to one command (not `root`, which the loop handles).
fn command(root: &str, line: &str) -> String {
    let Some((cmd, rest)) = line.split_once(' ') else {
        return "err command".to_string();
    };
    let result = match cmd {
        "get" => get(root, rest),
        "put" => put(root, rest),
        "link" => link(root, rest),
        "move" => move_(root, rest),
        _ => return "err command".to_string(),
    };
    match result {
        Ok(reply) => reply,
        Err(e) => format!("err {}", reason(e)),
    }
}

fn run(input: &str) -> String {
    let mut root = ".".to_string();
    let mut out = String::new();
    for line in input.lines() {
        if let Some(r) = line.strip_prefix("root ") {
            root = r.to_string();
        } else if !line.is_empty() {
            out.push_str(&command(&root, line));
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
