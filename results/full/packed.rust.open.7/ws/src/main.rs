//! The parser's command loop: one hex message per stdin line, one reply per stdout line.
mod contract;

use contract::{read_bytes, FieldLen, ParseError};
use std::io::Read;

/// The most bytes that all packed groups in one message may unpack to, together.
const MAX_UNPACKED: usize = 65536;
/// The most groups (types 8 and 9) that may sit inside each other.
const MAX_DEPTH: usize = 4;

/// Per-message state shared by every row of the message.
#[derive(Default)]
struct Ctx { unpacked: usize }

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

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.is_ascii() || s.len() % 2 != 0 { return None; }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// A field header at `buf[at]`: its type, its value's length and the index where the value starts.
/// The length is one byte (0 to 127), or 128 plus a count of 1 to 4 bytes of length, most significant first.
fn field_header(buf: &[u8], at: usize) -> Result<(u8, usize, usize), ParseError> {
    let kind = buf[at];
    if kind == 0 || kind > 10 { return Err(ParseError::BadType); }
    let first = *buf.get(at + 1).ok_or(ParseError::Truncated)?;
    let (len, value_at) = if first < 128 {
        (first as usize, at + 2)
    } else {
        let count = (first & 0x7f) as usize;
        if count == 0 || count > 4 { return Err(ParseError::TooLong); }
        let digits = buf.get(at + 2..at + 2 + count).ok_or(ParseError::Truncated)?;
        (digits.iter().fold(0usize, |n, &b| (n << 8) | b as usize), at + 2 + count)
    };
    let max = if kind == 7 { 4096 } else { 1024 };
    if len > max { return Err(ParseError::TooLong); }
    Ok((kind, len, value_at))
}

/// A base-128 number of at most 4 bytes at `v[at..]`, lowest 7 bits first, top bit set on all but the last.
/// Returns the number and the index after it.
fn base128(v: &[u8], at: usize) -> Result<(usize, usize), ParseError> {
    let mut n = 0usize;
    for i in 0..4 {
        let b = *v.get(at + i).ok_or(ParseError::Packed)?;
        n |= ((b & 0x7f) as usize) << (7 * i);
        if b < 128 { return Ok((n, at + i + 1)); }
    }
    Err(ParseError::Packed)
}

/// Unpack a packed group's value: its stated size, then blocks until the value ends.
fn unpack(v: &[u8], ctx: &mut Ctx) -> Result<Vec<u8>, ParseError> {
    let (size, mut at) = base128(v, 0)?;
    // Counted from the stated size alone, so it holds even if the blocks are bad.
    ctx.unpacked += size;
    if ctx.unpacked > MAX_UNPACKED { return Err(ParseError::TooBig); }
    let mut out = Vec::with_capacity(size);
    while at < v.len() {
        let b = v[at];
        at += 1;
        if b < 128 {
            let n = b as usize + 1;
            let lit = v.get(at..at + n).ok_or(ParseError::Packed)?;
            if out.len() + n > size { return Err(ParseError::Packed); }
            out.extend_from_slice(lit);
            at += n;
        } else {
            let n = (b & 0x7f) as usize + 3;
            let (dist, next) = base128(v, at)?;
            at = next;
            if dist == 0 || dist > out.len() || out.len() + n > size { return Err(ParseError::Packed); }
            for _ in 0..n {
                let byte = out[out.len() - dist];
                out.push(byte);
            }
        }
    }
    if out.len() != size { return Err(ParseError::Packed); }
    Ok(out)
}

/// A row of fields, each printed as `T:L:START`, `8:[...]` or `9:[...]`. `depth` is how many groups enclose it.
fn row(buf: &[u8], depth: usize, ctx: &mut Ctx) -> Result<Vec<String>, ParseError> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < buf.len() {
        let (kind, len, value_at) = field_header(buf, at)?;
        if (kind == 8 || kind == 9) && depth + 1 > MAX_DEPTH { return Err(ParseError::BadType); }
        if value_at + len > buf.len() { return Err(ParseError::Truncated); }
        let value = read_bytes(buf, value_at, FieldLen::new(len).ok_or(ParseError::TooLong)?);
        let text = match kind {
            8 => format!("8:[{}]", row(&value, depth + 1, ctx)?.join(" ")),
            9 => {
                let unpacked = unpack(&value, ctx)?;
                format!("9:[{}]", row(&unpacked, depth + 1, ctx)?.join(" "))
            }
            10 => {
                // The sum of every byte before this field in this row, as a 32-bit number.
                if len != 4 { return Err(ParseError::Checksum); }
                let sum = buf[..at].iter().fold(0u32, |s, &b| s.wrapping_add(b as u32));
                if u32::from_be_bytes([value[0], value[1], value[2], value[3]]) != sum {
                    return Err(ParseError::Checksum);
                }
                format!("10:4:{}", hex(&value))
            }
            _ => format!("{}:{}:{}", kind, len, hex(&value[..len.min(8)])),
        };
        out.push(text);
        at = value_at + len;
    }
    Ok(out)
}

fn reply(line: &str) -> String {
    let Some(bytes) = from_hex(line) else { return "err hex".to_string() };
    let mut ctx = Ctx::default();
    match row(&bytes, 0, &mut ctx) {
        Ok(fields) => {
            let mut s = "ok".to_string();
            for f in fields { s.push(' '); s.push_str(&f); }
            s
        }
        Err(e) => format!("err {}", reason(e)),
    }
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    for line in input.lines().filter(|l| !l.is_empty()) { println!("{}", reply(line)); }
}
