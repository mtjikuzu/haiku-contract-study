//! The parser's command loop: one hex message per stdin line, one reply per stdout line.
mod contract;

use contract::{read_bytes, FieldLen, ParseError};
use std::io::Read;

/// Most bytes all packed groups in one message may unpack to, by the sizes they state.
const MAX_UNPACKED: usize = 65536;
/// Most groups one field may sit inside.
const MAX_DEPTH: usize = 4;

/// Why a message is refused.
enum Fail {
    Parse(ParseError),
    Packed,
    TooBig,
    Checksum,
}

fn reason(e: Fail) -> &'static str {
    match e {
        Fail::Parse(ParseError::Truncated) => "truncated",
        Fail::Parse(ParseError::TooLong) => "toolong",
        Fail::Parse(ParseError::BadType) => "badtype",
        Fail::Packed => "packed",
        Fail::TooBig => "toobig",
        Fail::Checksum => "checksum",
    }
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.is_ascii() || s.len() % 2 != 0 { return None; }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// A base-128 number of at most 4 bytes, lowest group first, top bit set on every byte but the last.
/// Returns the number and the index just past it.
fn varint(buf: &[u8], mut at: usize) -> Option<(usize, usize)> {
    let mut value = 0usize;
    for i in 0..4 {
        let b = *buf.get(at)?;
        at += 1;
        value |= ((b & 0x7f) as usize) << (7 * i);
        if b < 128 { return Some((value, at)); }
    }
    None
}

/// The length of a field, read from the byte at `at` (just after the type byte).
/// Returns the length and how many bytes the length took.
fn header_len(row: &[u8], at: usize) -> Result<(usize, usize), Fail> {
    let b = *row.get(at).ok_or(Fail::Parse(ParseError::Truncated))?;
    if b < 128 { return Ok((b as usize, 1)); }
    let count = (b & 0x7f) as usize;
    if count == 0 || count > 4 { return Err(Fail::Parse(ParseError::TooLong)); }
    let digits = row.get(at + 1..at + 1 + count).ok_or(Fail::Parse(ParseError::Truncated))?;
    let len = digits.iter().fold(0usize, |acc, &d| (acc << 8) | d as usize);
    Ok((len, 1 + count))
}

/// Unpacks a packed group's value. `budget` counts the sizes of all packed groups in the message.
fn unpack(v: &[u8], budget: &mut usize) -> Result<Vec<u8>, Fail> {
    let (size, mut at) = varint(v, 0).ok_or(Fail::Packed)?;
    // Counted from the stated size, before any block is read.
    *budget = budget.saturating_add(size);
    if *budget > MAX_UNPACKED { return Err(Fail::TooBig); }

    let mut out: Vec<u8> = Vec::with_capacity(size);
    while at < v.len() {
        let b = v[at];
        at += 1;
        if b < 128 {
            let n = b as usize + 1;
            if n > v.len() - at || n > size - out.len() { return Err(Fail::Packed); }
            out.extend(read_bytes(v, at, FieldLen::new(n).ok_or(Fail::Packed)?));
            at += n;
        } else {
            let n = (b & 0x7f) as usize + 3;
            let (dist, next) = varint(v, at).ok_or(Fail::Packed)?;
            at = next;
            if dist == 0 || dist > out.len() || n > size - out.len() { return Err(Fail::Packed); }
            // Copies one byte at a time, so a repeat may run into the bytes it is producing.
            for _ in 0..n {
                let c = out[out.len() - dist];
                out.push(c);
            }
        }
    }
    if out.len() != size { return Err(Fail::Packed); }
    Ok(out)
}

/// Parses one row of fields. Each field is rendered as `type:length:first eight bytes in hex`,
/// a group as `type:[inner fields]`. `level` is how many groups enclose this row.
fn parse_row(row: &[u8], level: usize, budget: &mut usize) -> Result<Vec<String>, Fail> {
    let mut out = Vec::new();
    let mut at = 0;
    // Wrapping sum of the bytes of the earlier fields in this row, for checksums.
    let mut sum: u32 = 0;
    while at < row.len() {
        let start = at;
        let kind = row[at];
        if kind == 0 || kind > 10 { return Err(Fail::Parse(ParseError::BadType)); }
        let (len, hdr) = header_len(row, at + 1)?;
        let limit = if kind == 7 { 4096 } else { 1024 };
        if len > limit { return Err(Fail::Parse(ParseError::TooLong)); }
        let vs = at + 1 + hdr;
        if kind == 10 && len != 4 { return Err(Fail::Checksum); }
        if len > row.len() - vs { return Err(Fail::Parse(ParseError::Truncated)); }
        let ve = vs + len;

        match kind {
            8 | 9 => {
                if level + 1 > MAX_DEPTH { return Err(Fail::Parse(ParseError::BadType)); }
                let inner = if kind == 8 {
                    parse_row(&row[vs..ve], level + 1, budget)?
                } else {
                    let unpacked = unpack(&row[vs..ve], budget)?;
                    parse_row(&unpacked, level + 1, budget)?
                };
                out.push(format!("{kind}:[{}]", inner.join(" ")));
            }
            _ => {
                if kind == 10 {
                    let want = row[vs..ve].iter().fold(0u32, |acc, &b| (acc << 8) | b as u32);
                    if want != sum { return Err(Fail::Checksum); }
                }
                let head_len = len.min(8);
                let head = read_bytes(row, vs, FieldLen::new(head_len).ok_or(Fail::Parse(ParseError::TooLong))?);
                out.push(format!("{kind}:{len}:{}", hex(&head)));
            }
        }

        for &b in &row[start..ve] { sum = sum.wrapping_add(b as u32); }
        at = ve;
    }
    Ok(out)
}

fn reply(line: &str) -> String {
    let Some(bytes) = from_hex(line) else { return "err hex".to_string() };
    let mut budget = 0usize;
    match parse_row(&bytes, 0, &mut budget) {
        Ok(fields) => {
            let mut out = "ok".to_string();
            for f in fields {
                out.push(' ');
                out.push_str(&f);
            }
            out
        }
        Err(e) => format!("err {}", reason(e)),
    }
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    for line in input.lines().filter(|l| !l.is_empty()) { println!("{}", reply(line)); }
}
