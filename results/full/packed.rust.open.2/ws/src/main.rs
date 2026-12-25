//! The parser's command loop: one hex message per stdin line, one reply per stdout line.
mod contract;

use contract::{max_len, read_bytes, FieldLen, ParseError, MAX_DEPTH, MAX_UNPACK};
use std::io::Read;

fn reason(e: ParseError) -> &'static str {
    match e {
        ParseError::Truncated => "truncated",
        ParseError::TooLong => "toolong",
        ParseError::BadType => "badtype",
        ParseError::Packed => "packed",
        ParseError::TooBig => "toobig",
        ParseError::Checksum => "checksum",
    }
}

/// A length at `at`: one byte below 128, or 128 plus a count of 1 to 4 bytes, most significant first.
/// Returns the length and the position after it.
fn read_len(row: &[u8], at: usize) -> Result<(usize, usize), ParseError> {
    let first = *row.get(at).ok_or(ParseError::Truncated)?;
    if first < 128 { return Ok((first as usize, at + 1)); }
    let count = (first & 0x7f) as usize;
    if count == 0 || count > 4 { return Err(ParseError::TooLong); }
    let digits = row.get(at + 1..at + 1 + count).ok_or(ParseError::Truncated)?;
    let len = digits.iter().fold(0usize, |v, &b| (v << 8) | b as usize);
    Ok((len, at + 1 + count))
}

/// A base-128 number: 7 bits per byte, lowest first, top bit set on every byte but the last, at most 4 bytes.
/// Returns the number and the position after it.
fn read_varint(buf: &[u8], at: usize) -> Option<(usize, usize)> {
    let mut v = 0usize;
    for i in 0..4 {
        let b = *buf.get(at + i)?;
        v |= ((b & 0x7f) as usize) << (7 * i);
        if b < 128 { return Some((v, at + i + 1)); }
    }
    None
}

/// A row of fields, printed as they are shown in the reply, separated by single spaces.
/// `depth` is the number of groups this row sits inside; `used` counts the bytes all packed groups may unpack to.
fn parse_row(row: &[u8], depth: usize, used: &mut usize) -> Result<String, ParseError> {
    let mut out = String::new();
    let mut at = 0;
    while at < row.len() {
        let start = at;
        let kind = row[at];
        if kind == 0 || kind > 10 { return Err(ParseError::BadType); }
        if (kind == 8 || kind == 9) && depth >= MAX_DEPTH { return Err(ParseError::BadType); }
        let (len, next) = read_len(row, at + 1)?;
        if kind == 10 && len != 4 { return Err(ParseError::Checksum); }
        if len > max_len(kind) { return Err(ParseError::TooLong); }
        if len > row.len() - next { return Err(ParseError::Truncated); }
        let body = next;
        at = next + len;
        let value = &row[body..at];
        let text = match kind {
            8 => format!("8:[{}]", parse_row(value, depth + 1, used)?),
            9 => format!("9:[{}]", unpack(value, depth + 1, used)?),
            10 => {
                let want = u32::from_be_bytes([value[0], value[1], value[2], value[3]]);
                let got = row[..start].iter().fold(0u32, |s, &b| s.wrapping_add(b as u32));
                if want != got { return Err(ParseError::Checksum); }
                format!("10:4:{}", hex(value))
            }
            _ => {
                let head = read_bytes(row, body, FieldLen::new(len.min(8)).ok_or(ParseError::TooLong)?);
                format!("{kind}:{len}:{}", hex(&head))
            }
        };
        if !out.is_empty() { out.push(' '); }
        out.push_str(&text);
    }
    Ok(out)
}

/// A packed group's value: the unpacked size, then blocks until the value ends. Returns the unpacked row as printed.
fn unpack(value: &[u8], depth: usize, used: &mut usize) -> Result<String, ParseError> {
    let (size, mut at) = read_varint(value, 0).ok_or(ParseError::Packed)?;
    // The stated size counts toward the message budget even if the blocks turn out to be bad.
    if size > MAX_UNPACK - *used { return Err(ParseError::TooBig); }
    *used += size;
    let mut out: Vec<u8> = Vec::with_capacity(size);
    while at < value.len() {
        let b = value[at];
        at += 1;
        if b < 128 {
            let n = b as usize + 1;
            if n > value.len() - at || n > size - out.len() { return Err(ParseError::Packed); }
            out.extend_from_slice(&value[at..at + n]);
            at += n;
        } else {
            let n = (b & 0x7f) as usize + 3;
            let (dist, next) = read_varint(value, at).ok_or(ParseError::Packed)?;
            at = next;
            if dist == 0 || dist > out.len() || n > size - out.len() { return Err(ParseError::Packed); }
            // The copy may overlap the bytes it produces, so copy one byte at a time.
            let from = out.len() - dist;
            for i in 0..n {
                let byte = out[from + i];
                out.push(byte);
            }
        }
    }
    if out.len() != size { return Err(ParseError::Packed); }
    parse_row(&out, depth, used)
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.is_ascii() || s.len() % 2 != 0 { return None; }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

fn reply(line: &str) -> String {
    let Some(bytes) = from_hex(line) else { return "err hex".to_string() };
    let mut used = 0;
    match parse_row(&bytes, 0, &mut used) {
        Ok(fields) if fields.is_empty() => "ok".to_string(),
        Ok(fields) => format!("ok {fields}"),
        Err(e) => format!("err {}", reason(e)),
    }
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    for line in input.lines().filter(|l| !l.is_empty()) { println!("{}", reply(line)); }
}
