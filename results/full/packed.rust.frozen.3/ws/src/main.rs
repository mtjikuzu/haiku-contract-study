//! The parser's command loop: one hex message per stdin line, one reply per stdout line.
mod contract;

use contract::{read_bytes, FieldLen, MAX_READ};
use std::io::Read;

/// Most bytes all packed groups in one message may unpack to, together.
const MAX_UNPACKED: usize = 65536;
/// Most groups (of either kind) that may sit inside each other.
const MAX_DEPTH: usize = 4;

#[derive(Debug, Clone, Copy)]
enum Fault { Truncated, TooLong, BadType, Packed, TooBig, Checksum }

fn reason(e: Fault) -> &'static str {
    match e {
        Fault::Truncated => "truncated",
        Fault::TooLong => "toolong",
        Fault::BadType => "badtype",
        Fault::Packed => "packed",
        Fault::TooBig => "toobig",
        Fault::Checksum => "checksum",
    }
}

/// One parsed field, or a group (type 8) or packed group (type 9) holding a row of fields.
enum Node {
    Field { kind: u8, len: usize, head: Vec<u8> },
    Group { kind: u8, kids: Vec<Node> },
}

impl Node {
    fn show(&self) -> String {
        match self {
            Node::Field { kind, len, head } => format!("{kind}:{len}:{}", hex(head)),
            Node::Group { kind, kids } => {
                let inner: Vec<String> = kids.iter().map(Node::show).collect();
                format!("{kind}:[{}]", inner.join(" "))
            }
        }
    }
}

/// Copy `n` bytes at `at`. `n` must not exceed one read.
fn take(buf: &[u8], at: usize, n: usize) -> Vec<u8> {
    read_bytes(buf, at, FieldLen::new(n).expect("take: longer than one read"))
}

/// Sum (mod 2^32) and first eight bytes of the `len` bytes at `at`, read in pieces of one read each.
fn scan(buf: &[u8], at: usize, len: usize) -> (u32, Vec<u8>) {
    let mut sum = 0u32;
    let mut head = Vec::new();
    let mut off = 0;
    while off < len {
        let n = (len - off).min(MAX_READ);
        let chunk = take(buf, at + off, n);
        for &b in &chunk { sum = sum.wrapping_add(b as u32); }
        if head.len() < 8 { head.extend_from_slice(&chunk[..chunk.len().min(8 - head.len())]); }
        off += n;
    }
    (sum, head)
}

/// Read the field header at `at`: its type, its length, and where its value starts.
fn header(buf: &[u8], at: usize) -> Result<(u8, usize, usize), Fault> {
    let kind = buf[at];
    if !(1..=10).contains(&kind) { return Err(Fault::BadType); }
    let first = *buf.get(at + 1).ok_or(Fault::Truncated)?;
    let (len, start) = if first < 128 {
        (first as usize, at + 2)
    } else {
        let n = (first & 0x7f) as usize;
        if n == 0 || n > 4 { return Err(Fault::TooLong); }
        if buf.len() - (at + 2) < n { return Err(Fault::Truncated); }
        let len = take(buf, at + 2, n).iter().fold(0usize, |a, &b| (a << 8) | b as usize);
        (len, at + 2 + n)
    };
    let max = if kind == 7 { 4096 } else { 1024 };
    if len > max { return Err(Fault::TooLong); }
    if kind == 10 && len != 4 { return Err(Fault::Checksum); }
    if len > buf.len() - start { return Err(Fault::Truncated); }
    Ok((kind, len, start))
}

/// A base-128 number of at most 4 bytes, lowest group first.
fn varint(v: &[u8], at: &mut usize) -> Option<usize> {
    let mut n = 0usize;
    for i in 0..4 {
        let b = *v.get(*at)?;
        *at += 1;
        n |= ((b & 0x7f) as usize) << (7 * i);
        if b < 128 { return Some(n); }
    }
    None
}

/// A row of fields. `depth` counts the groups this row sits inside; `budget` is the unpacking left.
fn row(buf: &[u8], depth: usize, budget: &mut usize) -> Result<Vec<Node>, Fault> {
    let mut out = Vec::new();
    let mut at = 0;
    // Wrapping sum of every byte of the earlier fields in this row.
    let mut sum = 0u32;
    while at < buf.len() {
        let (kind, len, start) = header(buf, at)?;
        let (vsum, head) = scan(buf, start, len);
        if kind == 10 {
            let want = u32::from_be_bytes([head[0], head[1], head[2], head[3]]);
            if want != sum { return Err(Fault::Checksum); }
        }
        let node = match kind {
            8 | 9 => {
                if depth >= MAX_DEPTH { return Err(Fault::BadType); }
                let value = take(buf, start, len);
                let kids = if kind == 8 {
                    row(&value, depth + 1, budget)?
                } else {
                    unpack(&value, depth + 1, budget)?
                };
                Node::Group { kind, kids }
            }
            _ => Node::Field { kind, len, head },
        };
        out.push(node);
        let (hsum, _) = scan(buf, at, start - at);
        sum = sum.wrapping_add(hsum).wrapping_add(vsum);
        at = start + len;
    }
    Ok(out)
}

/// A packed group: the unpacked size, then blocks that expand to a row of fields.
fn unpack(v: &[u8], depth: usize, budget: &mut usize) -> Result<Vec<Node>, Fault> {
    let mut at = 0;
    let size = varint(v, &mut at).ok_or(Fault::Packed)?;
    if size > *budget { return Err(Fault::TooBig); }
    *budget -= size;
    let mut out: Vec<u8> = Vec::new();
    while at < v.len() {
        let b = v[at];
        at += 1;
        if b < 128 {
            let n = b as usize + 1;
            if n > v.len() - at || out.len() + n > size { return Err(Fault::Packed); }
            out.extend_from_slice(&take(v, at, n));
            at += n;
        } else {
            let count = (b & 0x7f) as usize + 3;
            let dist = varint(v, &mut at).ok_or(Fault::Packed)?;
            if dist == 0 || dist > out.len() || out.len() + count > size { return Err(Fault::Packed); }
            for _ in 0..count {
                let c = out[out.len() - dist];
                out.push(c);
            }
        }
    }
    if out.len() != size { return Err(Fault::Packed); }
    row(&out, depth, budget)
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.is_ascii() || s.len() % 2 != 0 { return None; }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

fn reply(line: &str) -> String {
    let Some(bytes) = from_hex(line) else { return "err hex".to_string() };
    let mut budget = MAX_UNPACKED;
    match row(&bytes, 0, &mut budget) {
        Ok(nodes) => {
            let mut out = "ok".to_string();
            for n in &nodes { out.push(' '); out.push_str(&n.show()); }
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
