//! The document store's command loop: one command per stdin line, one reply per stdout line.
mod contract;

use contract::{DocError, DocPath};
use std::io::Read;

fn fail(e: DocError) -> String {
    let why = match e {
        DocError::Missing => "missing",
        DocError::Refused => "refused",
        DocError::Io => "io",
    };
    format!("err {why}")
}

fn bad_command() -> Option<String> {
    Some("err command".to_string())
}

/// Run one command line. `None` means the line gets no reply.
fn command(root: &mut String, line: &str) -> Option<String> {
    let Some((verb, rest)) = line.split_once(' ') else { return bad_command() };
    let result: Result<String, DocError> = match verb {
        "root" => {
            *root = rest.to_string();
            return None;
        }
        "get" => DocPath::parse(rest)
            .and_then(|p| contract::read(root, &p))
            .map(|text| format!("ok {}", text.trim())),
        "put" => {
            let Some((path, text)) = rest.split_once(' ') else { return bad_command() };
            DocPath::parse(path)
                .and_then(|p| contract::save(root, &p, text))
                .map(|()| "ok saved".to_string())
        }
        "link" => {
            let Some((path, target)) = rest.split_once(' ') else { return bad_command() };
            DocPath::parse(path)
                .and_then(|p| contract::link(root, &p, target))
                .map(|()| "ok linked".to_string())
        }
        "move" => {
            let Some((from, to)) = rest.split_once(' ') else { return bad_command() };
            DocPath::parse(from)
                .and_then(|f| DocPath::parse(to).map(|t| (f, t)))
                .and_then(|(f, t)| contract::move_to(root, &f, &t))
                .map(|()| "ok moved".to_string())
        }
        _ => return bad_command(),
    };
    Some(result.unwrap_or_else(fail))
}

fn run(input: &str) -> String {
    let mut root = ".".to_string();
    let mut out = String::new();
    for line in input.lines() {
        if line.is_empty() { continue; }
        if let Some(reply) = command(&mut root, line) {
            out.push_str(&reply);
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
