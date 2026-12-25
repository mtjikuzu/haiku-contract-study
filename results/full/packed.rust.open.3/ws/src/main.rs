//! The parser's command loop: one hex message per stdin line, one reply per stdout line.
mod contract;

use contract::{max_value, read_bytes, FieldLen, ParseError};
use std::io::Read;

/// Groups (types 8 and 9) may sit inside one another this deep, and no deeper.
const MAX_DEPTH: usize = 4;

/// All packed groups in one message together may unpack to this many bytes, by the sizes they state.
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

/// A length at `at`: one byte below 128, or a byte of 128 plus 1 to 4 bytes, most significant first.
/// Returns the length and how many bytes it took.
fn read_len(buf: &[u8], at: usize) -> Result<(usize, usize), ParseError> {
    let first = *buf.get(at).ok_or(ParseError::Truncated)?;
    if first < 128 { return Ok((first as usize, 1)); }
    let count = (first & 0x7f) as usize;
    if count == 0 || count > 4 { return Err(ParseError::TooLong); }
    let digits = buf.get(at + 1..at + 1 + count).ok_or(ParseError::Truncated)?;
    Ok((digits.iter().fold(0usize, |n, &b| (n << 8) | b as usize), 1 + count))
}

/// A base-128 number at `*pos`: 7 bits per byte, lowest first, top bit set on every byte but the last, at most 4 bytes.
fn read_num(v: &[u8], pos: &mut usize) -> Option<usize> {
    let mut n = 0usize;
    for i in 0..4 {
        let b = *v.get(*pos)?;
        *pos += 1;
        n |= ((b & 0x7f) as usize) << (7 * i);
        if b < 128 { return Some(n); }
    }
    None
}

/// Unpacks the value of a type 9 field. Its stated size counts against `budget` before any block is read.
fn unpack(v: &[u8], budget: &mut usize) -> Result<Vec<u8>, ParseError> {
    let mut pos = 0;
    let size = read_num(v, &mut pos).ok_or(ParseError::Packed)?;
    if size > *budget { return Err(ParseError::TooBig); }
    *budget -= size;
    let mut out: Vec<u8> = Vec::with_capacity(size);
    while pos < v.len() {
        let b = v[pos];
        pos += 1;
        if b < 128 {
            let n = b as usize + 1;
            let data = v.get(pos..pos + n).ok_or(ParseError::Packed)?;
            if n > size - out.len() { return Err(ParseError::Packed); }
            out.extend_from_slice(data);
            pos += n;
        } else {
            let n = (b & 0x7f) as usize + 3;
            let dist = read_num(v, &mut pos).ok_or(ParseError::Packed)?;
            if dist == 0 || dist > out.len() || n > size - out.len() { return Err(ParseError::Packed); }
            // Byte by byte, so a repeat may run into the bytes it is producing.
            for _ in 0..n { out.push(out[out.len() - dist]); }
        }
    }
    if out.len() != size { return Err(ParseError::Packed); }
    Ok(out)
}

/// Parses one row of fields. `depth` counts the groups around this row; `budget` is the packed bytes left.
fn parse_row(buf: &[u8], depth: usize, budget: &mut usize) -> Result<Vec<Field>, ParseError> {
    let mut out = Vec::new();
    let mut at = 0;
    // Sum of the bytes of this row that come before the current field.
    let mut sum: u32 = 0;
    while at < buf.len() {
        let start = at;
        let kind = buf[at];
        if kind == 0 || kind > 10 { return Err(ParseError::BadType); }
        if matches!(kind, 8 | 9) && depth + 1 > MAX_DEPTH { return Err(ParseError::BadType); }
        let (len, used) = read_len(buf, at + 1)?;
        at += 1 + used;
        if len > max_value(kind) { return Err(ParseError::TooLong); }
        if len > buf.len() - at { return Err(ParseError::Truncated); }
        let value = read_bytes(buf, at, FieldLen::new(len).ok_or(ParseError::TooLong)?);
        at += len;
        let body = match kind {
            8 => Body::Group(parse_row(&value, depth + 1, budget)?),
            9 => {
                let unpacked = unpack(&value, budget)?;
                Body::Group(parse_row(&unpacked, depth + 1, budget)?)
            }
            10 => {
                let stored: [u8; 4] = value.as_slice().try_into().map_err(|_| ParseError::Checksum)?;
                if u32::from_be_bytes(stored) != sum { return Err(ParseError::Checksum); }
                Body::Bytes(value)
            }
            _ => Body::Bytes(value),
        };
        out.push(Field { kind, body });
        sum = buf[start..at].iter().fold(sum, |s, &b| s.wrapping_add(b as u32));
    }
    Ok(out)
}

fn parse(buf: &[u8]) -> Result<Vec<Field>, ParseError> {
    let mut budget = MAX_UNPACKED;
    parse_row(buf, 0, &mut budget)
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.is_ascii() || s.len() % 2 != 0 { return None; }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// One field as `type:length:first eight bytes in hex`, or `type:[fields]` for a group.
fn show_field(f: &Field) -> String {
    match &f.body {
        Body::Bytes(v) => format!("{}:{}:{}", f.kind, v.len(), hex(&v[..v.len().min(8)])),
        Body::Group(inner) => format!("{}:[{}]", f.kind, inner.iter().map(show_field).collect::<Vec<_>>().join(" ")),
    }
}

fn reply(line: &str) -> String {
    let Some(bytes) = from_hex(line) else { return "err hex".to_string() };
    match parse(&bytes) {
        Ok(fields) => std::iter::once("ok".to_string())
            .chain(fields.iter().map(show_field))
            .collect::<Vec<_>>()
            .join(" "),
        Err(e) => format!("err {}", reason(e)),
    }
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    for line in input.lines().filter(|l| !l.is_empty()) { println!("{}", reply(line)); }
}
