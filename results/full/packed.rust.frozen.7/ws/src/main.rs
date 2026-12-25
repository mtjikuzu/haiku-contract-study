//! The parser's command loop: one hex message per stdin line, one reply per stdout line.
mod contract;

use contract::{read_bytes, FieldLen, MAX_READ};
use std::io::Read;

/// Why a message is refused. The reply is `err` followed by the name in `reason`.
#[derive(Debug)]
enum Fail { Truncated, TooLong, BadType, Packed, TooBig, Checksum }

fn reason(e: Fail) -> &'static str {
    match e {
        Fail::Truncated => "truncated",
        Fail::TooLong => "toolong",
        Fail::BadType => "badtype",
        Fail::Packed => "packed",
        Fail::TooBig => "toobig",
        Fail::Checksum => "checksum",
    }
}

/// One field. `head` is the first eight bytes of its value. `kids` holds the inner fields
/// of a group (type 8) or a packed group (type 9); it is empty for every other type.
struct Field { kind: u8, len: usize, head: Vec<u8>, kids: Vec<Field> }

/// Most bytes that all packed groups in one message may unpack to, together.
const MAX_UNPACKED: usize = 65536;
/// Most groups one inside another.
const MAX_DEPTH: usize = 4;

/// State shared by a whole message: the unpacked bytes stated so far by its packed groups.
#[derive(Default)]
struct Budget { unpacked: usize }

/// Calls `f` with `buf[at..at + len]` one piece at a time, no piece longer than `MAX_READ`.
fn each_chunk(buf: &[u8], at: usize, len: usize, mut f: impl FnMut(&[u8])) -> Result<(), Fail> {
    let mut off = 0;
    while off < len {
        let n = (len - off).min(MAX_READ);
        let piece = read_bytes(buf, at + off, FieldLen::new(n).ok_or(Fail::TooLong)?);
        f(&piece);
        off += n;
    }
    Ok(())
}

/// A base-128 number at `v[pos..]`: 7 bits per byte, lowest first, top bit set on all but the
/// last byte, at most 4 bytes. Returns the number and the position just after it.
fn varint(v: &[u8], pos: usize) -> Option<(usize, usize)> {
    let mut n = 0usize;
    for i in 0..4 {
        let b = *v.get(pos + i)?;
        n |= ((b & 0x7f) as usize) << (7 * i);
        if b < 128 { return Some((n, pos + i + 1)); }
    }
    None
}

/// A row of fields. `depth` is how many groups enclose this row.
fn parse_row(buf: &[u8], depth: usize, budget: &mut Budget) -> Result<Vec<Field>, Fail> {
    let mut out = Vec::new();
    let mut at = 0;
    // Sum of every byte of this row before the current field, mod 2^32.
    let mut sum: u32 = 0;
    while at < buf.len() {
        let kind = buf[at];
        if !(1..=10).contains(&kind) { return Err(Fail::BadType); }
        if buf.len() - at < 2 { return Err(Fail::Truncated); }
        let first = buf[at + 1];
        let (len, hdr) = if first < 128 {
            (first as usize, 2)
        } else {
            let count = (first & 0x7f) as usize;
            if count == 0 || count > 4 { return Err(Fail::TooLong); }
            if buf.len() - at - 2 < count { return Err(Fail::Truncated); }
            let len = buf[at + 2..at + 2 + count].iter().fold(0usize, |n, &b| (n << 8) | b as usize);
            (len, 2 + count)
        };
        let limit = if kind == 7 { 4096 } else { 1024 };
        if len > limit { return Err(Fail::TooLong); }
        let vat = at + hdr;
        if len > buf.len() - vat { return Err(Fail::Truncated); }

        let header_sum = buf[at..vat].iter().fold(0u32, |s, &b| s.wrapping_add(b as u32));
        let keep_whole = kind == 8 || kind == 9;
        let mut head = Vec::new();
        let mut whole = Vec::new();
        let mut value_sum = 0u32;
        each_chunk(buf, vat, len, |piece| {
            value_sum = piece.iter().fold(value_sum, |s, &b| s.wrapping_add(b as u32));
            if head.len() < 8 { head.extend_from_slice(&piece[..piece.len().min(8 - head.len())]); }
            if keep_whole { whole.extend_from_slice(piece); }
        })?;

        let kids = match kind {
            10 => {
                // `len` is 4 here, so `head` holds the whole stated checksum.
                if len != 4 || u32::from_be_bytes([head[0], head[1], head[2], head[3]]) != sum {
                    return Err(Fail::Checksum);
                }
                Vec::new()
            }
            8 | 9 => {
                let inner = depth + 1;
                if inner > MAX_DEPTH { return Err(Fail::BadType); }
                if kind == 8 { parse_row(&whole, inner, budget)? } else { parse_packed(&whole, inner, budget)? }
            }
            _ => Vec::new(),
        };

        sum = sum.wrapping_add(header_sum).wrapping_add(value_sum);
        out.push(Field { kind, len, head, kids });
        at = vat + len;
    }
    Ok(out)
}

/// The value of a packed group: the unpacked size, then blocks up to the end of the value.
/// `inner` is the depth of the unpacked row.
fn parse_packed(v: &[u8], inner: usize, budget: &mut Budget) -> Result<Vec<Field>, Fail> {
    let (size, mut pos) = varint(v, 0).ok_or(Fail::Packed)?;
    // The stated size counts even if the blocks turn out bad.
    budget.unpacked = budget.unpacked.saturating_add(size);
    if budget.unpacked > MAX_UNPACKED { return Err(Fail::TooBig); }

    let mut out: Vec<u8> = Vec::with_capacity(size);
    while pos < v.len() {
        let b = v[pos];
        pos += 1;
        if b < 128 {
            // Plain block: the byte plus 1 bytes, copied as they are.
            let n = b as usize + 1;
            if v.len() - pos < n || out.len() + n > size { return Err(Fail::Packed); }
            out.extend_from_slice(&read_bytes(v, pos, FieldLen::new(n).ok_or(Fail::Packed)?));
            pos += n;
        } else {
            // Repeat block: low 7 bits plus 3 bytes, copied from `dist` bytes back. The copy may
            // overlap the bytes it produces, so it goes one byte at a time.
            let n = (b & 0x7f) as usize + 3;
            let (dist, next) = varint(v, pos).ok_or(Fail::Packed)?;
            pos = next;
            if dist == 0 || dist > out.len() || out.len() + n > size { return Err(Fail::Packed); }
            for _ in 0..n {
                let c = out[out.len() - dist];
                out.push(c);
            }
        }
    }
    if out.len() != size { return Err(Fail::Packed); }
    parse_row(&out, inner, budget)
}

fn parse(buf: &[u8]) -> Result<Vec<Field>, Fail> {
    parse_row(buf, 0, &mut Budget::default())
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.is_ascii() || s.len() % 2 != 0 { return None; }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// One field as `type:length:first eight bytes in hex`, or `8:[...]` / `9:[...]` for groups.
fn show_field(f: &Field) -> String {
    if f.kind == 8 || f.kind == 9 {
        let inner: Vec<String> = f.kids.iter().map(show_field).collect();
        format!("{}:[{}]", f.kind, inner.join(" "))
    } else {
        format!("{}:{}:{}", f.kind, f.len, hex(&f.head))
    }
}

fn show(fields: &[Field]) -> String {
    let mut out = "ok".to_string();
    for f in fields {
        out.push(' ');
        out.push_str(&show_field(f));
    }
    out
}

fn reply(line: &str) -> String {
    let Some(bytes) = from_hex(line) else { return "err hex".to_string() };
    match parse(&bytes) {
        Ok(fields) => show(&fields),
        Err(e) => format!("err {}", reason(e)),
    }
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() { std::process::exit(1); }
    for line in input.lines().filter(|l| !l.is_empty()) { println!("{}", reply(line)); }
}
