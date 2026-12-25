//! The contract of the message parser: how much one read may take, and from where.

#[derive(Debug)]
pub enum ParseError { Truncated, TooLong, BadType, Packed, TooBig, Checksum }

/// The most bytes a field of any type other than firmware (type 7) may hold.
pub const MAX_FIELD: usize = 1024;

/// The most bytes a firmware field (type 7) may hold.
pub const MAX_FIRMWARE: usize = 4096;

/// The most bytes one read may take from a message: the largest firmware field.
pub const MAX_READ: usize = MAX_FIRMWARE;

/// The longest value a field of this type may hold.
pub fn max_value(kind: u8) -> usize {
    if kind == 7 { MAX_FIRMWARE } else { MAX_FIELD }
}

/// The length of one read: never more than `MAX_READ`.
#[derive(Clone, Copy)]
pub struct FieldLen(usize);

impl FieldLen {
    pub fn new(n: usize) -> Option<FieldLen> { if n <= MAX_READ { Some(FieldLen(n)) } else { None } }
    pub fn get(self) -> usize { self.0 }
}

/// Copy `len` bytes of `buf` starting at `at`. The range must lie inside `buf`.
pub fn read_bytes(buf: &[u8], at: usize, len: FieldLen) -> Vec<u8> {
    assert!(at <= buf.len() && len.get() <= buf.len() - at, "read_bytes: range outside the message");
    buf[at..at + len.get()].to_vec()
}
