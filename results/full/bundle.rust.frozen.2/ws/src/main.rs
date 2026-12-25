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

fn done(r: Result<(), DocError>, ok: &str) -> String {
    match r {
        Ok(()) => format!("ok {ok}"),
        Err(e) => format!("err {}", reason(e)),
    }
}

/// Split at the first space. The rest is kept as it is, so text may contain spaces.
fn split_first(s: &str) -> (&str, &str) {
    s.split_once(' ').unwrap_or((s, ""))
}

fn get(root: &str, raw: &str) -> String {
    match store::get(root, raw) {
        Ok(text) => format!("ok {}", text.trim()),
        Err(e) => format!("err {}", reason(e)),
    }
}

fn run(input: &str) -> String {
    let mut root = ".".to_string();
    let mut out = String::new();
    for line in input.lines() {
        let reply = if let Some(r) = line.strip_prefix("root ") {
            root = r.to_string();
            continue;
        } else if let Some(raw) = line.strip_prefix("get ") {
            get(&root, raw)
        } else if let Some(rest) = line.strip_prefix("put ") {
            let (path, text) = split_first(rest);
            done(store::put(&root, path, text), "saved")
        } else if let Some(rest) = line.strip_prefix("link ") {
            let (path, target) = split_first(rest);
            done(store::link(&root, path, target), "linked")
        } else if let Some(rest) = line.strip_prefix("move ") {
            let (from, to) = split_first(rest);
            done(store::move_doc(&root, from, to), "moved")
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
