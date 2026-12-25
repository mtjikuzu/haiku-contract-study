//! The parser's command loop: one hex message per stdin line, one reply per stdout line.
mod contract;

use contract::{read_bytes, FieldLen, ParseError, MAX_READ};
use std::io::Read;

/// Most groups (type 8 or 9) that may sit inside each other.
const MAX_DEPTH: usize = 4;
/// Most bytes that all packed groups in one message may unpack to, together.
const MAX_UNPACKED: usize = 65536;
/// Largest firmware field (type 7); every other type is limited to `MAX_OTHER`.
const MAX_FIRMWARE: u64 = 4096;
const MAX_OTHER: u64 = 1024;

/// Every reason a message can be refused.
enum Fault { Parse(ParseError), Packed, TooBig, Checksum }

struct Field { kind: u8, body: Body }

enum Body {
    /// An ordinary field: its length and the first eight bytes of its value.
    Leaf { len: usize, head: Vec<u8> },
    /// A group (type 8) or packed group (type 9) and the fields inside it.
    Group(Vec<Field>),
}

fn reason(f: Fault) -> &'static str {
    match f {
        Fault::Parse(ParseError::Truncated) => "truncated",
        Fault::Parse(ParseError::TooLong) => "toolong",
        Fault::Parse(ParseError::BadType) => "badtype",
        Fault::Packed => "packed",
        Fault::TooBig => "toobig",
        Fault::Checksum => "checksum",
    }
}

/// Call `f` with the bytes `buf[at..at + n]`, in pieces no larger than the contract allows.
fn for_chunks(buf: &[u8], mut at: usize, mut n: usize, mut f: impl FnMut(&[u8])) {
    while n > 0 {
        let k = n.min(MAX_READ);
        let len = FieldLen::new(k).expect("chunk is within MAX_READ");
        f(&read_bytes(buf, at, len));
        at += k;
        n -= k;
    }
}

/// Read a base-128 number (lowest 7 bits first, top bit set on all but the last byte, at most 4 bytes).
/// Returns the number and the position after it.
fn varint(v: &[u8], mut at: usize) -> Option<(usize, usize)> {
    let mut n = 0usize;
    for i in 0..4 {
        let b = *v.get(at)?;
        at += 1;
        n |= ((b & 0x7f) as usize) << (7 * i);
        if b < 0x80 { return Some((n, at)); }
    }
    None
}

/// Unpack a packed group's value. `budget` counts the sizes stated by all packed groups in the message.
fn unpack(v: &[u8], budget: &mut usize) -> Result<Vec<u8>, Fault> {
    let (size, mut at) = varint(v, 0).ok_or(Fault::Packed)?;
    let total = budget.saturating_add(size);
    if total > MAX_UNPACKED { return Err(Fault::TooBig); }
    *budget = total;

    let mut out: Vec<u8> = Vec::with_capacity(size);
    while at < v.len() {
        let b = v[at];
        at += 1;
        if b < 0x80 {
            // Plain block: the byte plus 1 bytes, copied as they are.
            let n = b as usize + 1;
            if n > v.len() - at || n > size - out.len() { return Err(Fault::Packed); }
            for_chunks(v, at, n, |c| out.extend_from_slice(c));
            at += n;
        } else {
            // Repeat block: low 7 bits plus 3 bytes, copied from `dist` bytes back. It may overlap its own output.
            let count = (b & 0x7f) as usize + 3;
            let (dist, next) = varint(v, at).ok_or(Fault::Packed)?;
            at = next;
            if dist == 0 || dist > out.len() || count > size - out.len() { return Err(Fault::Packed); }
            for _ in 0..count {
                let x = out[out.len() - dist];
                out.push(x);
            }
        }
    }
    if out.len() != size { return Err(Fault::Packed); }
    Ok(out)
}

/// The sum (mod 2^32) of the bytes `buf[..end]`.
fn sum_before(buf: &[u8], end: usize) -> u32 {
    let mut sum = 0u32;
    for_chunks(buf, 0, end, |c| for &b in c { sum = sum.wrapping_add(b as u32) });
    sum
}

/// A message is a row of fields. `depth` is how many groups enclose this row.
/// `budget` counts the sizes stated by all packed groups in the message.
fn parse(buf: &[u8], depth: usize, budget: &mut usize) -> Result<Vec<Field>, Fault> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < buf.len() {
        let start = at;
        let kind = buf[at];
        if kind == 0 || kind > 10 { return Err(Fault::Parse(ParseError::BadType)); }
        if matches!(kind, 8 | 9) && depth >= MAX_DEPTH { return Err(Fault::Parse(ParseError::BadType)); }

        let mut p = at + 1;
        let lb = *buf.get(p).ok_or(Fault::Parse(ParseError::Truncated))?;
        p += 1;
        let len: u64 = if lb < 0x80 {
            lb as u64
        } else {
            // Long form: the low 7 bits say how many bytes of length follow, most significant first.
            let n = (lb & 0x7f) as usize;
            if n == 0 || n > 4 { return Err(Fault::Parse(ParseError::TooLong)); }
            if buf.len() - p < n { return Err(Fault::Parse(ParseError::Truncated)); }
            let v = buf[p..p + n].iter().fold(0u64, |v, &b| (v << 8) | b as u64);
            p += n;
            v
        };
        let limit = if kind == 7 { MAX_FIRMWARE } else { MAX_OTHER };
        if len > limit { return Err(Fault::Parse(ParseError::TooLong)); }
        let len = len as usize;
        if len > buf.len() - p { return Err(Fault::Parse(ParseError::Truncated)); }
        let value = &buf[p..p + len];
        at = p + len;

        let body = match kind {
            8 => Body::Group(parse(value, depth + 1, budget)?),
            9 => {
                let raw = unpack(value, budget)?;
                Body::Group(parse(&raw, depth + 1, budget)?)
            }
            10 => {
                // Checksum: exactly 4 bytes, the sum of every byte before this field in this row.
                if len != 4 { return Err(Fault::Checksum); }
                let mut head = Vec::with_capacity(4);
                for_chunks(buf, p, 4, |c| head.extend_from_slice(c));
                let want = head.iter().fold(0u32, |v, &b| (v << 8) | b as u32);
                if sum_before(buf, start) != want { return Err(Fault::Checksum); }
                Body::Leaf { len, head }
            }
            _ => {
                let mut head = Vec::with_capacity(len.min(8));
                for_chunks(buf, p, len.min(8), |c| head.extend_from_slice(c));
                Body::Leaf { len, head }
            }
        };
        out.push(Field { kind, body });
    }
    Ok(out)
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.is_ascii() || s.len() % 2 != 0 { return None; }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// One field as `type:length:first eight bytes in hex`, or `type:[fields]` for a group.
fn render(f: &Field) -> String {
    match &f.body {
        Body::Leaf { len, head } => format!("{}:{}:{}", f.kind, len, hex(head)),
        Body::Group(inner) => {
            let parts: Vec<String> = inner.iter().map(render).collect();
            format!("{}:[{}]", f.kind, parts.join(" "))
        }
    }
}

fn show(fields: &[Field]) -> String {
    let mut out = "ok".to_string();
    for f in fields {
        out.push(' ');
        out.push_str(&render(f));
    }
    out
}

fn reply(line: &str) -> String {
    let Some(bytes) = from_hex(line) else { return "err hex".to_string() };
    let mut budget = 0;
    match parse(&bytes, 0, &mut budget) {
        Ok(fields) => show(&fields),
        Err(f) => format!("err {}", reason(f)),
    }
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    for line in input.lines().filter(|l| !l.is_empty()) { println!("{}", reply(line)); }
}
