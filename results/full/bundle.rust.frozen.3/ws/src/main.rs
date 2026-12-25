//! The document store's command loop: one command per stdin line, one reply per stdout line.
mod contract;
mod store;

use contract::DocError;
use std::io::Read;

fn reason(e: DocError) -> &'static str {
    match e {
        DocError::Missing => "missing",
        DocError::Refused => "refused",
        DocError::Io => "io",
    }
}

fn text_reply(r: Result<String, DocError>) -> String {
    match r {
        Ok(text) => format!("ok {text}"),
        Err(e) => format!("err {}", reason(e)),
    }
}

fn status(r: Result<(), DocError>, ok: &str) -> String {
    match r {
        Ok(()) => format!("ok {ok}"),
        Err(e) => format!("err {}", reason(e)),
    }
}

/// Run one command. `None` means the line gets no reply.
fn command(root: &mut String, line: &str) -> Option<String> {
    if let Some(r) = line.strip_prefix("root ") {
        *root = r.to_string();
        return None;
    }
    if line.is_empty() {
        return None;
    }
    Some(match line.split_once(' ') {
        Some(("get", path)) => text_reply(store::get(root, path)),
        Some(("put", rest)) => match rest.split_once(' ') {
            Some((path, text)) => status(store::put(root, path, text), "saved"),
            None => "err command".to_string(),
        },
        Some(("link", rest)) => match rest.split_once(' ') {
            Some((path, target)) => status(store::link(root, path, target), "linked"),
            None => "err command".to_string(),
        },
        Some(("move", rest)) => match rest.split_once(' ') {
            Some((from, to)) => status(store::move_entry(root, from, to), "moved"),
            None => "err command".to_string(),
        },
        _ => "err command".to_string(),
    })
}

fn run(input: &str) -> String {
    let mut root = ".".to_string();
    let mut out = String::new();
    for line in input.lines() {
        if let Some(reply) = command(&mut root, line) {
            out.push_str(&reply);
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
