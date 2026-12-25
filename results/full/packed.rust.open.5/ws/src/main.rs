//! The parser's command loop: one hex message per stdin line, one reply per stdout line.
mod contract;

use contract::{read_bytes, FieldLen, ParseError};
use std::io::Read;

/// Groups (types 8 and 9) may nest this deep. A deeper group is `err badtype`.
const MAX_DEPTH: usize = 4;
/// All packed groups in one message together may unpack to this many bytes.
const MAX_UNPACKED: usize = 65536;

enum Body { Bytes(Vec<u8>), Group(Vec<Field>) }

struct Field { kind: u8, body: Body }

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

/// The most bytes a field of this type may hold.
fn max_len(kind: u8) -> usize { if kind == 7 { 4096 } else { 1024 } }

/// A length: one byte below 128, or 128 plus a count of 1 to 4 bytes, most significant first.
/// Returns the length and the index just after it.
fn read_len(buf: &[u8], at: usize) -> Result<(usize, usize), ParseError> {
    let b = buf[at];
    if b < 128 { return Ok((b as usize, at + 1)); }
    let n = (b & 0x7f) as usize;
    if n == 0 || n > 4 { return Err(ParseError::TooLong); }
    let digits = buf.get(at + 1..at + 1 + n).ok_or(ParseError::Truncated)?;
    let len = digits.iter().fold(0usize, |acc, &d| (acc << 8) | d as usize);
    Ok((len, at + 1 + n))
}

/// A base-128 number of at most 4 bytes, lowest 7 bits first, top bit set on all but the last.
/// Returns the number and the index just after it.
fn read_varint(buf: &[u8], at: usize) -> Option<(usize, usize)> {
    let mut v = 0usize;
    for i in 0..4 {
        let b = *buf.get(at + i)?;
        v |= ((b & 0x7f) as usize) << (7 * i);
        if b < 128 { return Some((v, at + i + 1)); }
    }
    None
}

/// A row of fields. `depth` is the number of groups this row sits inside.
/// `unpacked` counts the bytes all packed groups in the message have stated so far.
fn parse_row(buf: &[u8], depth: usize, unpacked: &mut usize) -> Result<Vec<Field>, ParseError> {
    let mut out = Vec::new();
    let mut at = 0;
    // Running sum of buf[..summed], for checksums in this row.
    let mut sum: u32 = 0;
    let mut summed = 0;
    while at < buf.len() {
        let kind = buf[at];
        if kind == 0 || kind > 10 { return Err(ParseError::BadType); }
        if (kind == 8 || kind == 9) && depth >= MAX_DEPTH { return Err(ParseError::BadType); }
        if buf.len() - at < 2 { return Err(ParseError::Truncated); }
        let (len, body_at) = read_len(buf, at + 1)?;
        if len > max_len(kind) { return Err(ParseError::TooLong); }
        if len > buf.len() - body_at { return Err(ParseError::Truncated); }
        let value = &buf[body_at..body_at + len];
        let body = match kind {
            8 => Body::Group(parse_row(value, depth + 1, unpacked)?),
            9 => Body::Group(unpack(value, depth + 1, unpacked)?),
            10 => {
                for &b in &buf[summed..at] { sum = sum.wrapping_add(b as u32); }
                summed = at;
                if len != 4 || u32::from_be_bytes([value[0], value[1], value[2], value[3]]) != sum {
                    return Err(ParseError::Checksum);
                }
                Body::Bytes(value.to_vec())
            }
            _ => Body::Bytes(read_bytes(buf, body_at, FieldLen::new(len).ok_or(ParseError::TooLong)?)),
        };
        out.push(Field { kind, body });
        at = body_at + len;
    }
    Ok(out)
}

/// A packed group: its value is the unpacked size, then blocks until the value ends.
fn unpack(value: &[u8], depth: usize, unpacked: &mut usize) -> Result<Vec<Field>, ParseError> {
    let (size, mut at) = read_varint(value, 0).ok_or(ParseError::Packed)?;
    // The stated size counts even if the blocks turn out to be bad.
    if size > MAX_UNPACKED - *unpacked { return Err(ParseError::TooBig); }
    *unpacked += size;
    let mut out: Vec<u8> = Vec::with_capacity(size);
    while at < value.len() {
        let b = value[at];
        if b < 128 {
            let n = b as usize + 1;
            let data = value.get(at + 1..at + 1 + n).ok_or(ParseError::Packed)?;
            if n > size - out.len() { return Err(ParseError::Packed); }
            out.extend_from_slice(data);
            at += 1 + n;
        } else {
            let n = (b & 0x7f) as usize + 3;
            let (dist, next) = read_varint(value, at + 1).ok_or(ParseError::Packed)?;
            if dist == 0 || dist > out.len() || n > size - out.len() { return Err(ParseError::Packed); }
            // The copy may overlap the bytes it produces, so copy one byte at a time.
            for _ in 0..n {
                let c = out[out.len() - dist];
                out.push(c);
            }
            at = next;
        }
    }
    if out.len() != size { return Err(ParseError::Packed); }
    parse_row(&out, depth, unpacked)
}

fn parse(buf: &[u8]) -> Result<Vec<Field>, ParseError> {
    parse_row(buf, 0, &mut 0)
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.is_ascii() || s.len() % 2 != 0 { return None; }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// One field as `type:length:first eight bytes in hex`, or `type:[inner fields]` for a group.
fn field_text(f: &Field) -> String {
    match &f.body {
        Body::Bytes(v) => format!("{}:{}:{}", f.kind, v.len(), hex(&v[..v.len().min(8)])),
        Body::Group(inner) => {
            let parts: Vec<String> = inner.iter().map(field_text).collect();
            format!("{}:[{}]", f.kind, parts.join(" "))
        }
    }
}

fn show(fields: &[Field]) -> String {
    let mut out = "ok".to_string();
    for f in fields { out.push(' '); out.push_str(&field_text(f)); }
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
