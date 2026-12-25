//! The parser's command loop: one hex message per stdin line, one reply per stdout line.
mod contract;

use contract::{read_bytes, FieldLen, ParseError, MAX_DEPTH, MAX_FIRMWARE, MAX_UNPACKED, MAX_VALUE};
use std::io::Read;

struct Field { kind: u8, body: Body }

enum Body {
    Bytes(Vec<u8>),
    /// The fields of a group (type 8) or a packed group (type 9).
    Fields(Vec<Field>),
}

/// What one message has used so far.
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

/// A base-128 number at `at`: 7 bits per byte, lowest first, the top bit set on every byte but
/// the last, at most 4 bytes. Returns the number and the index just after it.
fn number(buf: &[u8], at: usize) -> Option<(usize, usize)> {
    let mut v = 0usize;
    for i in 0..4 {
        let b = *buf.get(at + i)?;
        v |= ((b & 0x7f) as usize) << (7 * i);
        if b < 128 { return Some((v, at + i + 1)); }
    }
    None
}

/// A message is a row of fields. `level` is how many groups enclose this row.
fn parse_row(ctx: &mut Ctx, buf: &[u8], level: usize) -> Result<Vec<Field>, ParseError> {
    let mut out = Vec::new();
    let mut at = 0;
    // `sum` is the sum of `buf[..summed]`, kept up to date for checksum fields.
    let mut sum: u64 = 0;
    let mut summed = 0;
    while at < buf.len() {
        let start = at;
        let kind = buf[at];
        if kind == 0 || kind > 10 { return Err(ParseError::BadType); }
        if buf.len() - at < 2 { return Err(ParseError::Truncated); }
        let first = buf[at + 1];
        at += 2;
        let len = if first < 128 {
            first as usize
        } else {
            let n = (first & 0x7f) as usize;
            if n == 0 || n > 4 { return Err(ParseError::TooLong); }
            if buf.len() - at < n { return Err(ParseError::Truncated); }
            let v = buf[at..at + n].iter().fold(0usize, |v, &b| (v << 8) | b as usize);
            at += n;
            v
        };
        let max = if kind == 7 { MAX_FIRMWARE } else { MAX_VALUE };
        if len > max { return Err(ParseError::TooLong); }
        if len > buf.len() - at { return Err(ParseError::Truncated); }
        let value = read_bytes(buf, at, FieldLen::new(len).ok_or(ParseError::TooLong)?);
        at += len;

        let body = match kind {
            8 | 9 => {
                let inner = level + 1;
                if inner > MAX_DEPTH { return Err(ParseError::BadType); }
                let fields = if kind == 8 { parse_row(ctx, &value, inner)? } else { parse_packed(ctx, &value, inner)? };
                Body::Fields(fields)
            }
            10 => {
                if len != 4 { return Err(ParseError::Checksum); }
                for &b in &buf[summed..start] { sum += b as u64; }
                summed = start;
                let want = u32::from_be_bytes([value[0], value[1], value[2], value[3]]);
                if sum as u32 != want { return Err(ParseError::Checksum); }
                Body::Bytes(value)
            }
            _ => Body::Bytes(value),
        };
        out.push(Field { kind, body });
    }
    Ok(out)
}

/// A packed group's value: the unpacked size, then blocks. Parses the unpacked bytes as a row.
fn parse_packed(ctx: &mut Ctx, value: &[u8], level: usize) -> Result<Vec<Field>, ParseError> {
    let (size, mut at) = number(value, 0).ok_or(ParseError::Packed)?;
    // The stated size counts even if the blocks turn out to be bad, so check it first.
    ctx.unpacked += size;
    if ctx.unpacked > MAX_UNPACKED { return Err(ParseError::TooBig); }

    let mut out: Vec<u8> = Vec::with_capacity(size);
    while at < value.len() {
        let b = value[at];
        at += 1;
        if b < 128 {
            // Plain block: the byte plus 1 literal bytes.
            let n = b as usize + 1;
            if value.len() - at < n || out.len() + n > size { return Err(ParseError::Packed); }
            out.extend_from_slice(&value[at..at + n]);
            at += n;
        } else {
            // Repeat block: the low 7 bits plus 3 bytes, copied from `dist` bytes back.
            let n = (b & 0x7f) as usize + 3;
            let (dist, next) = number(value, at).ok_or(ParseError::Packed)?;
            at = next;
            if dist == 0 || dist > out.len() || out.len() + n > size { return Err(ParseError::Packed); }
            // Byte by byte, so a repeat may run into the bytes it is producing.
            for _ in 0..n {
                let c = out[out.len() - dist];
                out.push(c);
            }
        }
    }
    if out.len() != size { return Err(ParseError::Packed); }
    parse_row(ctx, &out, level)
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.is_ascii() || s.len() % 2 != 0 { return None; }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// One field as `type:length:first eight bytes in hex`, or `type:[fields]` for a group.
fn show_field(f: &Field, out: &mut String) {
    match &f.body {
        Body::Bytes(v) => {
            let n = v.len();
            out.push_str(&format!("{}:{}:{}", f.kind, n, hex(&v[..n.min(8)])));
        }
        Body::Fields(fields) => {
            out.push_str(&format!("{}:[", f.kind));
            for (i, inner) in fields.iter().enumerate() {
                if i > 0 { out.push(' '); }
                show_field(inner, out);
            }
            out.push(']');
        }
    }
}

fn show(fields: &[Field]) -> String {
    let mut out = "ok".to_string();
    for f in fields {
        out.push(' ');
        show_field(f, &mut out);
    }
    out
}

fn reply(line: &str) -> String {
    let Some(bytes) = from_hex(line) else { return "err hex".to_string() };
    match parse_row(&mut Ctx { unpacked: 0 }, &bytes, 0) {
        Ok(fields) => show(&fields),
        Err(e) => format!("err {}", reason(e)),
    }
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    for line in input.lines().filter(|l| !l.is_empty()) { println!("{}", reply(line)); }
}
