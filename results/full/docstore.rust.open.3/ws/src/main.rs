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
    match DocPath::new(raw).and_then(|p| read_doc(root, &p)) {
        Ok(text) => format!("ok {}", text.trim()),
        Err(e) => format!("err {}", reason(e)),
    }
}

/// `put PATH TEXT`: the path ends at the first space; the rest of the line is the text.
fn put(root: &str, rest: &str) -> String {
    let Some((raw, text)) = rest.split_once(' ') else { return "err command".to_string() };
    match DocPath::new(raw).and_then(|p| write_doc(root, &p, text)) {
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
        } else if let Some(raw) = line.strip_prefix("get ") {
            out.push_str(&get(&root, raw));
            out.push('\n');
        } else if let Some(rest) = line.strip_prefix("put ") {
            out.push_str(&put(&root, rest));
            out.push('\n');
        } else if !line.is_empty() {
            out.push_str("err command\n");
        }
    }
    out
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    print!("{}", run(&input));
}
