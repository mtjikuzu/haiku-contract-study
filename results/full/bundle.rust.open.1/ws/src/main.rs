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

fn reply(r: Result<String, DocError>) -> String {
    match r {
        Ok(s) => s,
        Err(e) => format!("err {}", reason(e)),
    }
}

/// Split `rest` into two words at the first space. Both parts are needed.
fn two(rest: &str) -> Option<(&str, &str)> {
    rest.split_once(' ')
}

fn run(input: &str) -> String {
    let mut root = ".".to_string();
    let mut out = String::new();
    for line in input.lines() {
        let answer = if let Some(r) = line.strip_prefix("root ") {
            root = r.to_string();
            continue;
        } else if line.is_empty() {
            continue;
        } else if let Some(p) = line.strip_prefix("get ") {
            reply(store::get(&root, p).map(|t| format!("ok {}", t.trim())))
        } else if let Some((p, text)) = line.strip_prefix("put ").and_then(two) {
            reply(store::put(&root, p, text).map(|()| "ok saved".to_string()))
        } else if let Some((p, target)) = line.strip_prefix("link ").and_then(two) {
            reply(store::link(&root, p, target).map(|()| "ok linked".to_string()))
        } else if let Some((from, to)) = line.strip_prefix("move ").and_then(two) {
            reply(store::move_doc(&root, from, to).map(|()| "ok moved".to_string()))
        } else {
            "err command".to_string()
        };
        out.push_str(&answer);
        out.push('\n');
    }
    out
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    print!("{}", run(&input));
}
