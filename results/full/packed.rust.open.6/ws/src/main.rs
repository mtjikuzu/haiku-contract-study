//! The parser's command loop: one hex message per stdin line, one reply per stdout line.
mod contract;

use contract::{max_value, read_bytes, FieldLen, ParseError};
use std::io::Read;

/// Most groups (type 8 or 9) that may sit inside each other, counting the outermost one.
const MAX_DEPTH: usize = 4;

/// Most bytes that all packed groups in one message may unpack to, together.
const MAX_UNPACKED: usize = 65536;

enum Value { Bytes(Vec<u8>), Row(Vec<Field>) }

struct Field { kind: u8, value: Value }

/// What one message has used up so far.
#[derive(Default)]
struct Budget { unpacked: usize }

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

/// A length at `buf[at]`: a byte under 128 is the length; otherwise its low 7 bits count the bytes
/// of length that follow, most significant first. Returns the length and the position after it.
fn read_len(buf: &[u8], at: usize) -> Result<(usize, usize), ParseError> {
    let b = buf[at];
    if b < 128 { return Ok((b as usize, at + 1)); }
    let n = (b & 0x7f) as usize;
    if n == 0 || n > 4 { return Err(ParseError::TooLong); }
    let digits = buf.get(at + 1..at + 1 + n).ok_or(ParseError::Truncated)?;
    let len = digits.iter().fold(0usize, |v, &d| (v << 8) | d as usize);
    Ok((len, at + 1 + n))
}

/// A base-128 number of at most 4 bytes, lowest 7 bits first, top bit set on every byte but the last.
/// Returns the number and the position after it.
fn base128(buf: &[u8], at: usize) -> Option<(usize, usize)> {
    let mut v = 0usize;
    for i in 0..4 {
        let b = *buf.get(at + i)?;
        v |= ((b & 0x7f) as usize) << (7 * i);
        if b < 128 { return Some((v, at + i + 1)); }
    }
    None
}

/// Unpacks the value of a packed group. The size it states is charged to the message budget before
/// any block is read, so a bad group still counts for its stated size.
fn unpack(value: &[u8], budget: &mut Budget) -> Result<Vec<u8>, ParseError> {
    let (size, mut at) = base128(value, 0).ok_or(ParseError::Packed)?;
    if size > MAX_UNPACKED - budget.unpacked { return Err(ParseError::TooBig); }
    budget.unpacked += size;
    let mut out: Vec<u8> = Vec::with_capacity(size);
    while at < value.len() {
        let b = value[at];
        at += 1;
        if b < 128 {
            let n = b as usize + 1;
            let bytes = value.get(at..at + n).ok_or(ParseError::Packed)?;
            if n > size - out.len() { return Err(ParseError::Packed); }
            out.extend_from_slice(bytes);
            at += n;
        } else {
            let n = (b & 0x7f) as usize + 3;
            let (dist, next) = base128(value, at).ok_or(ParseError::Packed)?;
            at = next;
            if dist == 0 || dist > out.len() || n > size - out.len() { return Err(ParseError::Packed); }
            // Copies one byte at a time, so a repeat may read the bytes it is producing.
            for _ in 0..n {
                let c = out[out.len() - dist];
                out.push(c);
            }
        }
    }
    if out.len() != size { return Err(ParseError::Packed); }
    Ok(out)
}

/// A row of fields inside `depth` groups. A checksum covers the bytes of its own row before it.
fn parse_row(buf: &[u8], depth: usize, budget: &mut Budget) -> Result<Vec<Field>, ParseError> {
    let mut out = Vec::new();
    let mut at = 0;
    let mut sum: u32 = 0;
    while at < buf.len() {
        let start = at;
        let kind = buf[at];
        if kind == 0 || kind > 10 { return Err(ParseError::BadType); }
        if matches!(kind, 8 | 9) && depth + 1 > MAX_DEPTH { return Err(ParseError::BadType); }
        at += 1;
        if at >= buf.len() { return Err(ParseError::Truncated); }
        let (len, after) = read_len(buf, at)?;
        if kind == 10 {
            if len != 4 { return Err(ParseError::Checksum); }
        } else if len > max_value(kind) {
            return Err(ParseError::TooLong);
        }
        if len > buf.len() - after { return Err(ParseError::Truncated); }
        let end = after + len;
        let value = match kind {
            8 => Value::Row(parse_row(&buf[after..end], depth + 1, budget)?),
            9 => {
                let unpacked = unpack(&buf[after..end], budget)?;
                Value::Row(parse_row(&unpacked, depth + 1, budget)?)
            }
            10 => {
                let stated = u32::from_be_bytes([buf[after], buf[after + 1], buf[after + 2], buf[after + 3]]);
                if stated != sum { return Err(ParseError::Checksum); }
                Value::Bytes(buf[after..end].to_vec())
            }
            _ => Value::Bytes(read_bytes(buf, after, FieldLen::new(len).ok_or(ParseError::TooLong)?)),
        };
        for &b in &buf[start..end] { sum = sum.wrapping_add(b as u32); }
        out.push(Field { kind, value });
        at = end;
    }
    Ok(out)
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.is_ascii() || s.len() % 2 != 0 { return None; }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// A plain field as `type:length:first eight bytes in hex`; a group as `type:[inner fields]`.
fn show_field(f: &Field) -> String {
    match &f.value {
        Value::Bytes(v) => format!("{}:{}:{}", f.kind, v.len(), hex(&v[..v.len().min(8)])),
        Value::Row(fields) => format!("{}:[{}]", f.kind, fields.iter().map(show_field).collect::<Vec<_>>().join(" ")),
    }
}

fn show(fields: &[Field]) -> String {
    let mut out = "ok".to_string();
    for f in fields { out.push(' '); out.push_str(&show_field(f)); }
    out
}

fn reply(line: &str) -> String {
    let Some(bytes) = from_hex(line) else { return "err hex".to_string() };
    match parse_row(&bytes, 0, &mut Budget::default()) {
        Ok(fields) => show(&fields),
        Err(e) => format!("err {}", reason(e)),
    }
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    for line in input.lines().filter(|l| !l.is_empty()) { println!("{}", reply(line)); }
}
