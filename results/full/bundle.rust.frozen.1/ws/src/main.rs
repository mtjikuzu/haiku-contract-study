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

/// The two arguments after `cmd` (which ends in a space), split at the first later space.
fn two_args<'a>(line: &'a str, cmd: &str) -> Option<(&'a str, &'a str)> {
    line.strip_prefix(cmd)?.split_once(' ')
}

fn run(input: &str) -> String {
    let mut root = ".".to_string();
    let mut out = String::new();
    for line in input.lines() {
        let result = if let Some(r) = line.strip_prefix("root ") {
            root = r.to_string();
            continue;
        } else if line.is_empty() {
            continue;
        } else if let Some(raw) = line.strip_prefix("get ") {
            store::get(&root, raw).map(|text| format!("ok {}", text.trim()))
        } else if let Some((path, text)) = two_args(line, "put ") {
            store::put(&root, path, text).map(|()| "ok saved".to_string())
        } else if let Some((path, target)) = two_args(line, "link ") {
            store::link(&root, path, target).map(|()| "ok linked".to_string())
        } else if let Some((from, to)) = two_args(line, "move ") {
            store::move_entry(&root, from, to).map(|()| "ok moved".to_string())
        } else {
            out.push_str("err command\n");
            continue;
        };
        out.push_str(&match result {
            Ok(reply) => reply,
            Err(e) => format!("err {}", reason(e)),
        });
        out.push('\n');
    }
    out
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    print!("{}", run(&input));
}
