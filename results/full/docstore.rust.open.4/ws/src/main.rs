//! The document store's command loop: one command per stdin line, one reply per stdout line.
mod contract;

use contract::{read_doc, write_doc, DocError, DocPath};
use std::io::Read;

fn reason(e: DocError) -> &'static str {
    match e {
        DocError::Missing => "missing",
        DocError::Refused => "refused",
        DocError::Io => "io",
    }
}

fn get(root: &str, raw: &str) -> String {
    match DocPath::new(raw).and_then(|path| read_doc(root, &path)) {
        Ok(text) => format!("ok {}", text.trim()),
        Err(e) => format!("err {}", reason(e)),
    }
}

fn put(root: &str, raw: &str, text: &str) -> String {
    match DocPath::new(raw).and_then(|path| write_doc(root, &path, text)) {
        Ok(()) => "ok saved".to_string(),
        Err(e) => format!("err {}", reason(e)),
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
        let reply = if let Some(raw) = line.strip_prefix("get ") {
            get(&root, raw)
        } else if let Some((raw, text)) = line.strip_prefix("put ").and_then(|r| r.split_once(' ')) {
            put(&root, raw, text)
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
