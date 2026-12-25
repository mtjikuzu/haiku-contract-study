//! The contract of the message parser: how much one read may take, and from where.

#[derive(Debug)]
pub enum ParseError { Truncated, TooLong, BadType, Packed, TooBig, Checksum }

/// The most bytes one read may take from a message: the largest field value, firmware (type 7).
/// Every other type is held to 1024 bytes by the parser.
pub const MAX_READ: usize = 4096;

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
