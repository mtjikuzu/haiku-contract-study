//! The parser's command loop: one hex message per stdin line, one reply per stdout line.
mod contract;

use contract::{read_bytes, FieldLen};
use std::io::Read;

/// Most groups (types 8 and 9) one inside another. A group at this depth is `badtype`.
const MAX_DEPTH: usize = 4;
/// Most bytes all packed groups in one message may unpack to, taken together.
const MAX_UNPACKED: usize = 65536;
/// Largest value of a firmware field (type 7).
const MAX_FIRMWARE: usize = 4096;
/// Largest value of any other field.
const MAX_VALUE: usize = 1024;
/// Most bytes of a value shown in a reply.
const PREVIEW: usize = 8;

/// Why a message is refused. Each one prints as `err NAME`.
#[derive(Debug, Clone, Copy)]
enum Fault { Truncated, TooLong, BadType, Packed, TooBig, Checksum }

fn reason(f: Fault) -> &'static str {
    match f {
        Fault::Truncated => "truncated",
        Fault::TooLong => "toolong",
        Fault::BadType => "badtype",
        Fault::Packed => "packed",
        Fault::TooBig => "toobig",
        Fault::Checksum => "checksum",
    }
}

/// Copy `n` bytes of `buf` from `at`. The caller has checked that they lie inside `buf`.
fn copy(buf: &[u8], at: usize, n: usize) -> Result<Vec<u8>, Fault> {
    FieldLen::new(n).map(|len| read_bytes(buf, at, len)).ok_or(Fault::TooLong)
}

/// A base-128 number at `at`: 7 bits per byte, lowest first, top bit set on every byte but the
/// last, at most 4 bytes. Returns the number and the index just after it.
fn base128(buf: &[u8], at: usize) -> Option<(usize, usize)> {
    let mut value = 0;
    for i in 0..4 {
        let b = *buf.get(at + i)?;
        value |= ((b & 0x7f) as usize) << (7 * i);
        if b < 128 { return Some((value, at + i + 1)); }
    }
    None
}

/// Unpack a packed group's value into its row of bytes. `budget` totals the sizes all packed
/// groups of the message state; a group's stated size counts even when its blocks are bad.
fn unpack(value: &[u8], budget: &mut usize) -> Result<Vec<u8>, Fault> {
    let (size, mut at) = base128(value, 0).ok_or(Fault::Packed)?;
    *budget += size;
    if *budget > MAX_UNPACKED { return Err(Fault::TooBig); }
    let mut out = Vec::with_capacity(size);
    while at < value.len() {
        let head = value[at];
        if head < 128 {
            let n = head as usize + 1;
            if n > value.len() - (at + 1) || n > size - out.len() { return Err(Fault::Packed); }
            out.extend(copy(value, at + 1, n)?);
            at += 1 + n;
        } else {
            let count = (head & 0x7f) as usize + 3;
            let (dist, next) = base128(value, at + 1).ok_or(Fault::Packed)?;
            at = next;
            if dist == 0 || dist > out.len() || count > size - out.len() { return Err(Fault::Packed); }
            for _ in 0..count {
                let b = out[out.len() - dist];
                out.push(b);
            }
        }
    }
    if out.len() != size { return Err(Fault::Packed); }
    Ok(out)
}

/// Parse one row of fields. `level` counts the groups around the row. Returns each field as text.
fn row(buf: &[u8], level: usize, budget: &mut usize) -> Result<Vec<String>, Fault> {
    let mut fields = Vec::new();
    let mut at = 0;
    // A checksum is over every byte of this row before it: `sum` covers `buf[..summed]`.
    let (mut sum, mut summed) = (0u32, 0usize);
    while at < buf.len() {
        let kind = buf[at];
        if !(1..=10).contains(&kind) { return Err(Fault::BadType); }
        if (kind == 8 || kind == 9) && level >= MAX_DEPTH { return Err(Fault::BadType); }
        let first = *buf.get(at + 1).ok_or(Fault::Truncated)?;
        let (len, head) = if first < 128 {
            (first as usize, 2)
        } else {
            let count = (first & 0x7f) as usize;
            if !(1..=4).contains(&count) { return Err(Fault::TooLong); }
            let digits = buf.get(at + 2..at + 2 + count).ok_or(Fault::Truncated)?;
            (digits.iter().fold(0, |n, &b| (n << 8) | b as usize), 2 + count)
        };
        let max = if kind == 7 { MAX_FIRMWARE } else { MAX_VALUE };
        if len > max { return Err(Fault::TooLong); }
        let start = at + head;
        if len > buf.len() - start { return Err(Fault::Truncated); }
        let value = &buf[start..start + len];
        if kind == 10 {
            for &b in &buf[summed..at] { sum = sum.wrapping_add(b as u32); }
            summed = at;
        }
        let text = match kind {
            8 => format!("8:[{}]", row(value, level + 1, budget)?.join(" ")),
            9 => {
                let unpacked = unpack(value, budget)?;
                format!("9:[{}]", row(&unpacked, level + 1, budget)?.join(" "))
            }
            10 => {
                let stated = match value {
                    [a, b, c, d] => u32::from_be_bytes([*a, *b, *c, *d]),
                    _ => return Err(Fault::Checksum),
                };
                if stated != sum { return Err(Fault::Checksum); }
                format!("10:4:{}", hex(&copy(value, 0, 4)?))
            }
            _ => format!("{kind}:{len}:{}", hex(&copy(value, 0, len.min(PREVIEW))?)),
        };
        fields.push(text);
        at = start + len;
    }
    Ok(fields)
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.is_ascii() || s.len() % 2 != 0 { return None; }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

fn reply(line: &str) -> String {
    let Some(bytes) = from_hex(line) else { return "err hex".to_string() };
    let mut budget = 0;
    match row(&bytes, 0, &mut budget) {
        Ok(fields) => {
            let mut out = "ok".to_string();
            for f in fields { out.push(' '); out.push_str(&f); }
            out
        }
        Err(f) => format!("err {}", reason(f)),
    }
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    for line in input.lines().filter(|l| !l.is_empty()) { println!("{}", reply(line)); }
}
