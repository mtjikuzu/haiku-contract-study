//! The document store's command loop: one command per stdin line, one reply per stdout line.
mod contract;
mod store;

use contract::{parse_path, DocError};
use std::io::Read;
use store::Store;

fn reason(e: DocError) -> String {
    let r = match e {
        DocError::Missing => "missing",
        DocError::Refused => "refused",
        DocError::Io => "io",
    };
    format!("err {r}")
}

/// Run one command line (not `root`, which the caller handles) and return its reply.
fn command(root: &str, line: &str) -> String {
    let Some((cmd, rest)) = line.split_once(' ') else { return "err command".into() };
    match cmd {
        "get" => match parse_path(rest).and_then(|p| Store::new(root).get(&p)) {
            Ok(text) => format!("ok {}", text.trim()),
            Err(e) => reason(e),
        },
        "put" => {
            let Some((path, text)) = rest.split_once(' ') else { return "err command".into() };
            match parse_path(path).and_then(|p| Store::new(root).put(&p, text)) {
                Ok(()) => "ok saved".into(),
                Err(e) => reason(e),
            }
        }
        "link" => {
            let Some((path, target)) = rest.split_once(' ') else { return "err command".into() };
            match parse_path(path).and_then(|p| Store::new(root).link(&p, target)) {
                Ok(()) => "ok linked".into(),
                Err(e) => reason(e),
            }
        }
        "move" => {
            let Some((from, to)) = rest.split_once(' ') else { return "err command".into() };
            let names = parse_path(from).and_then(|f| Ok((f, parse_path(to)?)));
            match names.and_then(|(f, t)| Store::new(root).move_entry(&f, &t)) {
                Ok(()) => "ok moved".into(),
                Err(e) => reason(e),
            }
        }
        _ => "err command".into(),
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
        if line.is_empty() { continue; }
        out.push_str(&command(&root, line));
        out.push('\n');
    }
    out
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    print!("{}", run(&input));
}
