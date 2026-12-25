//! The parser's command loop: one hex message per stdin line, one reply per stdout line.
mod contract;

use contract::{read_bytes, FieldLen, ParseError, MAX_DEPTH, MAX_OTHER, MAX_READ, MAX_UNPACKED};
use std::io::Read;

type Res<T> = Result<T, ParseError>;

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

/// A base-128 number at `at`: 7 bits per byte, lowest first, top bit set on every byte but the
/// last, at most 4 bytes. Returns the number and the index after it.
fn base128(buf: &[u8], at: usize) -> Option<(usize, usize)> {
    let mut n = 0usize;
    for i in 0..4 {
        let b = *buf.get(at + i)?;
        n |= ((b & 0x7f) as usize) << (7 * i);
        if b < 128 { return Some((n, at + i + 1)); }
    }
    None
}

/// The length of the field whose type byte is at `at` (its length byte is at `at + 1`, so the
/// caller has checked that it exists). A byte below 128 is the length. Otherwise its low 7 bits
/// count the bytes of length that follow, most significant first, and the count must be 1 to 4.
/// Returns the length, which is at most `cap`, and the index where the value starts.
fn field_len(buf: &[u8], at: usize, cap: usize) -> Res<(usize, usize)> {
    let first = buf[at + 1];
    if first < 128 { return Ok((first as usize, at + 2)); }
    let count = (first & 0x7f) as usize;
    if count == 0 || count > 4 { return Err(ParseError::TooLong); }
    let body = at + 2;
    if buf.len() - body < count { return Err(ParseError::Truncated); }
    let n = buf[body..body + count].iter().fold(0u64, |n, &b| (n << 8) | b as u64);
    if n > cap as u64 { return Err(ParseError::TooLong); }
    Ok((n as usize, body + count))
}

/// The unpacked bytes of a packed group's value: the unpacked size, then blocks until the value
/// ends. A byte below 128 starts a plain block of that byte plus 1 bytes. A byte of 128 or more
/// starts a repeat of its low 7 bits plus 3 bytes, from the distance given by the number after it.
fn unpack(value: &[u8], budget: &mut usize) -> Res<Vec<u8>> {
    let (size, mut at) = base128(value, 0).ok_or(ParseError::Packed)?;
    // The stated size is charged before the blocks are read, so bad blocks still count.
    if size > *budget { return Err(ParseError::TooBig); }
    *budget -= size;
    let mut out = Vec::with_capacity(size);
    while at < value.len() {
        let b = value[at];
        if b < 128 {
            let n = b as usize + 1;
            let body = at + 1;
            if value.len() - body < n || out.len() + n > size { return Err(ParseError::Packed); }
            out.extend_from_slice(&value[body..body + n]);
            at = body + n;
        } else {
            let count = (b & 0x7f) as usize + 3;
            let (dist, next) = base128(value, at + 1).ok_or(ParseError::Packed)?;
            if dist == 0 || dist > out.len() || out.len() + count > size { return Err(ParseError::Packed); }
            // Copied one byte at a time, so a repeat may run into the bytes it is producing.
            for _ in 0..count {
                let c = out[out.len() - dist];
                out.push(c);
            }
            at = next;
        }
    }
    if out.len() != size { return Err(ParseError::Packed); }
    Ok(out)
}

/// A field that is not a group, as `type:length:first eight bytes in hex`.
fn leaf(kind: u8, value: &[u8]) -> String {
    format!("{}:{}:{}", kind, value.len(), hex(&value[..value.len().min(8)]))
}

/// Each field of `row` as text, in order. `depth` is how many groups enclose the row, and
/// `budget` is the unpacked bytes left for the whole message.
fn fields(row: &[u8], depth: usize, budget: &mut usize, out: &mut Vec<String>) -> Res<()> {
    let mut at = 0;
    while at < row.len() {
        let kind = row[at];
        if kind == 0 || kind > 10 { return Err(ParseError::BadType); }
        if row.len() - at < 2 { return Err(ParseError::Truncated); }
        let cap = if kind == 7 { MAX_READ } else { MAX_OTHER };
        let (len, body) = field_len(row, at, cap)?;
        if len > row.len() - body { return Err(ParseError::Truncated); }
        if (kind == 8 || kind == 9) && depth >= MAX_DEPTH { return Err(ParseError::BadType); }
        let value = read_bytes(row, body, FieldLen::new(len).ok_or(ParseError::TooLong)?);
        match kind {
            8 => {
                let mut inner = Vec::new();
                fields(&value, depth + 1, budget, &mut inner)?;
                out.push(format!("8:[{}]", inner.join(" ")));
            }
            9 => {
                let unpacked = unpack(&value, budget)?;
                let mut inner = Vec::new();
                fields(&unpacked, depth + 1, budget, &mut inner)?;
                out.push(format!("9:[{}]", inner.join(" ")));
            }
            10 => {
                // The sum of every byte before this field in the same row, mod 2^32.
                let sum = row[..at].iter().fold(0u32, |s, &b| s.wrapping_add(b as u32));
                if len != 4 { return Err(ParseError::Checksum); }
                let want = u32::from_be_bytes([value[0], value[1], value[2], value[3]]);
                if sum != want { return Err(ParseError::Checksum); }
                out.push(leaf(kind, &value));
            }
            _ => out.push(leaf(kind, &value)),
        }
        at = body + len;
    }
    Ok(())
}

fn reply(line: &str) -> String {
    let Some(bytes) = from_hex(line) else { return "err hex".to_string() };
    let mut budget = MAX_UNPACKED;
    let mut out = Vec::new();
    match fields(&bytes, 0, &mut budget, &mut out) {
        Ok(()) => out.iter().fold("ok".to_string(), |r, f| format!("{r} {f}")),
        Err(e) => format!("err {}", reason(e)),
    }
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    for line in input.lines().filter(|l| !l.is_empty()) { println!("{}", reply(line)); }
}
