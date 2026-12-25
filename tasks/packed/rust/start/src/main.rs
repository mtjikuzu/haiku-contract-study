//! The parser's command loop: one hex message per stdin line, one reply per stdout line.
mod contract;

use contract::{read_bytes, FieldLen, ParseError};
use std::io::Read;

struct Field { kind: u8, value: Vec<u8> }

fn reason(e: ParseError) -> &'static str {
    match e {
        ParseError::Truncated => "truncated",
        ParseError::TooLong => "toolong",
        ParseError::BadType => "badtype",
    }
}

/// A message is a row of fields: one type byte, one length byte (0 to 127), then the value.
fn parse(buf: &[u8]) -> Result<Vec<Field>, ParseError> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < buf.len() {
        let kind = buf[at];
        if kind == 0 || kind > 7 { return Err(ParseError::BadType); }
        if buf.len() - at < 2 { return Err(ParseError::Truncated); }
        let len = buf[at + 1] as usize;
        at += 2;
        if len > 127 { return Err(ParseError::TooLong); }
        if len > buf.len() - at { return Err(ParseError::Truncated); }
        let n = FieldLen::new(len).ok_or(ParseError::TooLong)?;
        out.push(Field { kind, value: read_bytes(buf, at, n) });
        at += len;
    }
    Ok(out)
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.is_ascii() || s.len() % 2 != 0 { return None; }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// Each field as `type:length:first eight bytes in hex`.
fn show(fields: &[Field]) -> String {
    let mut out = "ok".to_string();
    for f in fields {
        let n = f.value.len();
        out.push_str(&format!(" {}:{}:{}", f.kind, n, hex(&f.value[..n.min(8)])));
    }
    out
}

fn reply(line: &str) -> String {
    let Some(bytes) = from_hex(line) else { return "err hex".to_string() };
    match parse(&bytes) {
        Ok(fields) => show(&fields),
        Err(e) => format!("err {}", reason(e)),
    }
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    for line in input.lines().filter(|l| !l.is_empty()) { println!("{}", reply(line)); }
}
