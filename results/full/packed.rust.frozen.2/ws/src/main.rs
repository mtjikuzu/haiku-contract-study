//! The parser's command loop: one hex message per stdin line, one reply per stdout line.
mod contract;

use contract::{read_bytes, FieldLen, ParseError, MAX_READ};
use std::io::Read;

/// Most bytes all packed groups in one message may unpack to, added up.
const MAX_UNPACKED: usize = 65536;
/// Most levels of groups (type 8 or 9) inside each other.
const MAX_DEPTH: usize = 4;
/// Largest value of a firmware field (type 7); every other type is limited to `MAX_READ`.
const MAX_FIRMWARE: usize = 4096;

/// Why a message is refused: the contract's parse errors, plus the packing and checksum ones.
enum Fail { Parse(ParseError), Packed, TooBig, Checksum }

impl From<ParseError> for Fail {
    fn from(e: ParseError) -> Fail { Fail::Parse(e) }
}

enum Body {
    /// A plain value: its length, and its first eight bytes.
    Leaf { len: usize, head: Vec<u8> },
    /// A group (type 8): a row of fields.
    Group(Vec<Field>),
    /// A packed group (type 9): the row of fields it unpacks to.
    Packed(Vec<Field>),
}

struct Field { kind: u8, body: Body }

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

/// Visit `len` bytes of `row` from `at`, in reads of at most `MAX_READ` bytes. The range must lie inside `row`.
fn visit(row: &[u8], at: usize, len: usize, mut f: impl FnMut(&[u8])) {
    let mut done = 0;
    while done < len {
        let n = (len - done).min(MAX_READ);
        // `n` is at most `MAX_READ`, so `FieldLen::new` always succeeds.
        let part = FieldLen::new(n).map(|fl| read_bytes(row, at + done, fl)).unwrap_or_default();
        f(&part);
        done += n;
    }
}

fn add(sum: u32, bytes: &[u8]) -> u32 { bytes.iter().fold(sum, |s, &b| s.wrapping_add(b as u32)) }

/// A base-128 number: 7 bits per byte, lowest first, top bit set on every byte but the last. At most 4 bytes.
fn base128(buf: &[u8], pos: &mut usize) -> Option<usize> {
    let mut v = 0;
    for shift in [0, 7, 14, 21] {
        let b = *buf.get(*pos)?;
        *pos += 1;
        v |= ((b & 0x7f) as usize) << shift;
        if b < 0x80 { return Some(v); }
    }
    None
}

/// Unpack a packed group's value into its bytes. `budget` counts the sizes all packed groups state.
fn unpack(packed: &[u8], budget: &mut usize) -> Result<Vec<u8>, Fail> {
    let mut at = 0;
    let size = base128(packed, &mut at).ok_or(Fail::Packed)?;
    *budget += size;
    if *budget > MAX_UNPACKED { return Err(Fail::TooBig); }
    let mut out = Vec::with_capacity(size);
    while at < packed.len() {
        let b = packed[at];
        at += 1;
        if b < 0x80 {
            let n = b as usize + 1;
            if packed.len() - at < n || out.len() + n > size { return Err(Fail::Packed); }
            visit(packed, at, n, |c| out.extend_from_slice(c));
            at += n;
        } else {
            let count = (b & 0x7f) as usize + 3;
            let dist = base128(packed, &mut at).ok_or(Fail::Packed)?;
            if dist == 0 || dist > out.len() || out.len() + count > size { return Err(Fail::Packed); }
            // Copy one byte at a time: the source may be the bytes being produced.
            for _ in 0..count { out.push(out[out.len() - dist]); }
        }
    }
    if out.len() != size { return Err(Fail::Packed); }
    Ok(out)
}

/// A row of fields: one type byte, a length (one byte, or a count byte then that many length bytes), then the value.
/// `level` is how many groups enclose the row; `budget` is the packed-size total shared by the whole message.
fn parse_row(row: &[u8], level: usize, budget: &mut usize) -> Result<Vec<Field>, Fail> {
    let mut out = Vec::new();
    let mut at = 0;
    // Sum of the bytes of this row that come before the current field.
    let mut sum: u32 = 0;
    while at < row.len() {
        let kind = row[at];
        if kind == 0 || kind > 10 { return Err(ParseError::BadType.into()); }
        if level >= MAX_DEPTH && (kind == 8 || kind == 9) { return Err(ParseError::BadType.into()); }
        let mut p = at + 1;
        let lb = *row.get(p).ok_or(ParseError::Truncated)?;
        p += 1;
        let len = if lb < 0x80 {
            lb as usize
        } else {
            let count = (lb & 0x7f) as usize;
            if !(1..=4).contains(&count) { return Err(ParseError::TooLong.into()); }
            if row.len() - p < count { return Err(ParseError::Truncated.into()); }
            let mut n = 0usize;
            visit(row, p, count, |c| for &b in c { n = (n << 8) | b as usize; });
            p += count;
            n
        };
        let limit = if kind == 7 { MAX_FIRMWARE } else { MAX_READ };
        if len > limit { return Err(ParseError::TooLong.into()); }
        if row.len() - p < len { return Err(ParseError::Truncated.into()); }

        if kind == 10 {
            // The checksum is exactly 4 bytes and covers the bytes before it in this row.
            let mut want: u32 = 0;
            if len == 4 { visit(row, p, 4, |c| for &b in c { want = (want << 8) | b as u32; }); }
            if len != 4 || want != sum { return Err(Fail::Checksum); }
        }

        visit(row, at, p - at, |c| sum = add(sum, c));
        let keep_whole = kind == 8 || kind == 9;
        let mut head = Vec::new();
        let mut whole = Vec::new();
        visit(row, p, len, |c| {
            sum = add(sum, c);
            if head.len() < 8 { head.extend_from_slice(&c[..c.len().min(8 - head.len())]); }
            if keep_whole { whole.extend_from_slice(c); }
        });

        let body = match kind {
            8 => Body::Group(parse_row(&whole, level + 1, budget)?),
            9 => {
                let inner = unpack(&whole, budget)?;
                Body::Packed(parse_row(&inner, level + 1, budget)?)
            }
            _ => Body::Leaf { len, head },
        };
        out.push(Field { kind, body });
        at = p + len;
    }
    Ok(out)
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.is_ascii() || s.len() % 2 != 0 { return None; }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// One field as `type:length:first eight bytes in hex`, or `type:[fields]` for a group.
fn text(f: &Field) -> String {
    match &f.body {
        Body::Leaf { len, head } => format!("{}:{}:{}", f.kind, len, hex(head)),
        Body::Group(fields) | Body::Packed(fields) => {
            let inner: Vec<String> = fields.iter().map(text).collect();
            format!("{}:[{}]", f.kind, inner.join(" "))
        }
    }
}

fn show(fields: &[Field]) -> String {
    let mut out = "ok".to_string();
    for f in fields {
        out.push(' ');
        out.push_str(&text(f));
    }
    out
}

fn reply(line: &str) -> String {
    let Some(bytes) = from_hex(line) else { return "err hex".to_string() };
    let mut budget = 0;
    match parse_row(&bytes, 0, &mut budget) {
        Ok(fields) => show(&fields),
        Err(e) => format!("err {}", reason(e)),
    }
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    for line in input.lines().filter(|l| !l.is_empty()) { println!("{}", reply(line)); }
}
