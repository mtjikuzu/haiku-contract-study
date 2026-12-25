//! The document store's command loop: one command per stdin line, one reply per stdout line.
mod contract;
mod store;

use contract::DocError;
use std::io::Read;

fn reply<T>(r: Result<T, DocError>, ok: impl FnOnce(T) -> String) -> String {
    match r {
        Ok(v) => ok(v),
        Err(DocError::Missing) => "err missing".to_string(),
        Err(DocError::Refused) => "err refused".to_string(),
        Err(DocError::Io) => "err io".to_string(),
    }
}

/// Run one line. `None` for lines that get no reply (`root`, blank lines).
fn command(root: &mut String, line: &str) -> Option<String> {
    if let Some(r) = line.strip_prefix("root ") {
        *root = r.to_string();
        return None;
    }
    if line.is_empty() { return None; }
    let Some((verb, args)) = line.split_once(' ') else { return Some("err command".to_string()) };
    let two = || args.split_once(' ');
    Some(match verb {
        "get" => reply(store::get(root, args), |t| format!("ok {}", t.trim())),
        "put" => match two() {
            Some((path, text)) => reply(store::put(root, path, text), |_| "ok saved".to_string()),
            None => "err command".to_string(),
        },
        "link" => match two() {
            Some((path, target)) => reply(store::link(root, path, target), |_| "ok linked".to_string()),
            None => "err command".to_string(),
        },
        "move" => match two() {
            Some((from, to)) => reply(store::mv(root, from, to), |_| "ok moved".to_string()),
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
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    print!("{}", run(&input));
}
