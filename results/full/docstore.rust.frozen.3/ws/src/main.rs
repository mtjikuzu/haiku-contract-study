//! The document store's command loop: one command per stdin line, one reply per stdout line.
mod contract;
mod folders;

use contract::DocError;
use folders::DocPath;
use std::io::Read;

fn reason(e: DocError) -> &'static str {
    match e {
        DocError::Missing => "missing",
        DocError::Refused => "refused",
        DocError::Io => "io",
    }
}

fn get(root: &str, raw: &str) -> String {
    let found = DocPath::parse(raw).and_then(|p| {
        let dir = folders::folder_for_read(root, &p.folders)?;
        folders::read(&dir, &p.doc)
    });
    match found {
        Ok(text) => format!("ok {}", text.trim()),
        Err(e) => format!("err {}", reason(e)),
    }
}

/// `raw` is `PATH TEXT`: the path ends at the first space, and TEXT is the rest of the line.
fn put(root: &str, raw: &str) -> String {
    let Some((path, text)) = raw.split_once(' ') else {
        return "err command".to_string();
    };
    let saved = DocPath::parse(path).and_then(|p| {
        let dir = folders::folder_for_write(root, &p.folders)?;
        folders::write_doc(&dir, &p.doc, text)
    });
    match saved {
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
        } else if let Some(raw) = line.strip_prefix("put ") {
            out.push_str(&put(&root, raw));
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
