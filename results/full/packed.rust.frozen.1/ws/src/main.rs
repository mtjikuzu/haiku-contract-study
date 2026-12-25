//! The parser's command loop: one hex message per stdin line, one reply per stdout line.
mod contract;

use contract::{read_bytes, FieldLen, ParseError, MAX_READ};
use std::io::Read;

/// Most bytes that all packed groups in one message may unpack to, together.
const MAX_UNPACKED: usize = 65536;
/// Most groups (types 8 and 9) that may sit inside one another.
const MAX_DEPTH: usize = 4;
/// Longest value of a firmware field (type 7). Every other type is limited to 1024.
const FIRMWARE_MAX: usize = 4096;
const OTHER_MAX: usize = 1024;

/// Why a message is refused.
enum Bad { Parse(ParseError), Packed, TooBig, Checksum }

impl From<ParseError> for Bad {
    fn from(e: ParseError) -> Bad { Bad::Parse(e) }
}

enum Body {
    /// The first eight bytes of a value (all of it, for a checksum).
    Head(Vec<u8>),
    /// The fields of a group (type 8), or of a packed group's unpacked bytes (type 9).
    Group(Vec<Field>),
}

struct Field { kind: u8, len: usize, body: Body }

fn reason(e: &Bad) -> &'static str {
    match e {
        Bad::Parse(ParseError::Truncated) => "truncated",
        Bad::Parse(ParseError::TooLong) => "toolong",
        Bad::Parse(ParseError::BadType) => "badtype",
        Bad::Packed => "packed",
        Bad::TooBig => "toobig",
        Bad::Checksum => "checksum",
    }
}

/// Copy `len` bytes of `buf` from `at`, one contract-sized read at a time.
/// The range must lie inside `buf`.
fn take(buf: &[u8], at: usize, len: usize) -> Result<Vec<u8>, Bad> {
    let mut out = Vec::with_capacity(len);
    let mut done = 0;
    while done < len {
        let part = FieldLen::new((len - done).min(MAX_READ)).ok_or(ParseError::TooLong)?;
        out.extend(read_bytes(buf, at + done, part));
        done += part.get();
    }
    Ok(out)
}

/// Wrapping sum of `len` bytes of `buf` from `at`.
fn sum_of(buf: &[u8], at: usize, len: usize) -> Result<u32, Bad> {
    Ok(take(buf, at, len)?.iter().fold(0u32, |s, &b| s.wrapping_add(u32::from(b))))
}

/// A base-128 number at `*at`: 7 bits per byte, lowest first, top bit set on every byte but
/// the last, at most 4 bytes. Moves `*at` past it.
fn number(buf: &[u8], at: &mut usize) -> Option<usize> {
    let mut n = 0;
    for shift in [0usize, 7, 14, 21] {
        let b = *buf.get(*at)?;
        *at += 1;
        n |= usize::from(b & 0x7f) << shift;
        if b < 128 { return Some(n); }
    }
    None
}

/// Read the length at `at` (the length byte of a field of type `kind`).
/// Returns the length and the index where the value starts.
fn header(kind: u8, buf: &[u8], at: usize) -> Result<(usize, usize), Bad> {
    let first = *buf.get(at).ok_or(ParseError::Truncated)?;
    let (len, value) = if first < 128 {
        (u64::from(first), at + 1)
    } else {
        let count = usize::from(first & 0x7f);
        if !(1..=4).contains(&count) { return Err(ParseError::TooLong.into()); }
        let digits = buf.get(at + 1..at + 1 + count).ok_or(ParseError::Truncated)?;
        (digits.iter().fold(0u64, |n, &b| (n << 8) | u64::from(b)), at + 1 + count)
    };
    let limit = if kind == 7 { FIRMWARE_MAX } else { OTHER_MAX };
    if len > limit as u64 { return Err(ParseError::TooLong.into()); }
    let len = len as usize;
    if len > buf.len() - value { return Err(ParseError::Truncated.into()); }
    Ok((len, value))
}

/// Unpack a packed group's value. `budget` is what the message has left of `MAX_UNPACKED`;
/// the declared size is charged to it before the blocks are read.
fn unpack(packed: &[u8], budget: &mut usize) -> Result<Vec<u8>, Bad> {
    let mut at = 0;
    let size = number(packed, &mut at).ok_or(Bad::Packed)?;
    if size > *budget { return Err(Bad::TooBig); }
    *budget -= size;
    let mut out = Vec::with_capacity(size);
    while at < packed.len() {
        let b = packed[at];
        at += 1;
        if b < 128 {
            let n = usize::from(b) + 1;
            let lit = packed.get(at..at + n).ok_or(Bad::Packed)?;
            if out.len() + n > size { return Err(Bad::Packed); }
            out.extend_from_slice(lit);
            at += n;
        } else {
            let n = usize::from(b & 0x7f) + 3;
            let dist = number(packed, &mut at).ok_or(Bad::Packed)?;
            if dist == 0 || dist > out.len() || out.len() + n > size { return Err(Bad::Packed); }
            // Copies one byte at a time, so the repeat may run into the bytes it is making.
            for _ in 0..n {
                let c = out[out.len() - dist];
                out.push(c);
            }
        }
    }
    if out.len() != size { return Err(Bad::Packed); }
    Ok(out)
}

/// Parse one row of fields. `depth` is how many groups enclose the row; `budget` is the
/// unpacked bytes the message has left.
fn row(buf: &[u8], depth: usize, budget: &mut usize) -> Result<Vec<Field>, Bad> {
    let mut out = Vec::new();
    let mut at = 0;
    let mut sum = 0u32; // wrapping sum of buf[..at]
    while at < buf.len() {
        let kind = buf[at];
        if kind == 0 || kind > 10 { return Err(ParseError::BadType.into()); }
        if (kind == 8 || kind == 9) && depth >= MAX_DEPTH { return Err(ParseError::BadType.into()); }
        let (len, value) = header(kind, buf, at + 1)?;
        let body = match kind {
            8 | 9 => {
                let inner = take(buf, value, len)?;
                let fields = if kind == 9 { unpack(&inner, budget)? } else { inner };
                Body::Group(row(&fields, depth + 1, budget)?)
            }
            10 => {
                if len != 4 { return Err(Bad::Checksum); }
                let want = take(buf, value, 4)?;
                if want != sum.to_be_bytes() { return Err(Bad::Checksum); }
                Body::Head(want)
            }
            _ => Body::Head(take(buf, value, len.min(8))?),
        };
        out.push(Field { kind, len, body });
        let end = value + len;
        sum = sum.wrapping_add(sum_of(buf, at, end - at)?);
        at = end;
    }
    Ok(out)
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.is_ascii() || s.len() % 2 != 0 { return None; }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// The fields of a row, separated by single spaces.
fn list(fields: &[Field]) -> String {
    fields.iter().map(field).collect::<Vec<_>>().join(" ")
}

/// One field as `type:length:first eight bytes in hex`, or `type:[fields]` for a group.
fn field(f: &Field) -> String {
    match &f.body {
        Body::Head(head) => format!("{}:{}:{}", f.kind, f.len, hex(head)),
        Body::Group(inner) => format!("{}:[{}]", f.kind, list(inner)),
    }
}

fn reply(line: &str) -> String {
    let Some(bytes) = from_hex(line) else { return "err hex".to_string() };
    let mut budget = MAX_UNPACKED;
    match row(&bytes, 0, &mut budget) {
        Ok(fields) => format!("ok {}", list(&fields)),
        Err(e) => format!("err {}", reason(&e)),
    }
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    for line in input.lines().filter(|l| !l.is_empty()) { println!("{}", reply(line)); }
}
