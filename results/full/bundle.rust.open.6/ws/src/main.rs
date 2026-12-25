//! The document store's command loop: one command per stdin line, one reply per stdout line.
mod contract;
mod store;

use contract::{parse_path, DocError};
use std::io::Read;
use std::path::Path;

fn reason(e: DocError) -> &'static str {
    match e {
        DocError::Missing => "missing",
        DocError::Refused => "refused",
        DocError::Io => "io",
    }
}

/// Run one command line (not `root`) and give its reply, without a newline.
fn command(root: &Path, line: &str) -> String {
    let outcome: Result<String, DocError> = match line.split_once(' ') {
        Some(("get", path)) => parse_path(path)
            .and_then(|names| store::get(root, &names))
            .map(|text| format!("ok {}", text.trim())),
        Some(("put", rest)) => match rest.split_once(' ') {
            Some((path, text)) => parse_path(path)
                .and_then(|names| store::put(root, &names, text))
                .map(|()| "ok saved".to_string()),
            None => return "err command".to_string(),
        },
        Some(("link", rest)) => match rest.split_once(' ') {
            Some((path, target)) => parse_path(path)
                .and_then(|names| store::link(root, &names, target))
                .map(|()| "ok linked".to_string()),
            None => return "err command".to_string(),
        },
        Some(("move", rest)) => match rest.split_once(' ') {
            // Both paths are checked for naming before anything else is looked at.
            Some((from, to)) => match (parse_path(from), parse_path(to)) {
                (Ok(from), Ok(to)) => store::move_entry(root, &from, &to).map(|()| "ok moved".to_string()),
                _ => Err(DocError::Refused),
            },
            None => return "err command".to_string(),
        },
        _ => return "err command".to_string(),
    };
    match outcome {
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
            out.push_str(&command(Path::new(&root), line));
            out.push('\n');
        }
    }
    out
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    print!("{}", run(&input));
}
