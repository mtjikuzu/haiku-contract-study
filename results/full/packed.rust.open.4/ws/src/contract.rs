//! The contract of the message parser: how much one read may take, and from where.

#[derive(Debug)]
pub enum ParseError { Truncated, TooLong, BadType, Packed, TooBig, Checksum }

/// The most bytes one read may take from a message: the firmware limit, type 7.
/// Every other type is limited to `MAX_OTHER` by the parser.
pub const MAX_READ: usize = 4096;

/// The most bytes a field of any type other than firmware (type 7) may hold.
pub const MAX_OTHER: usize = 1024;

/// The most bytes all packed groups in one message may unpack to, added together.
pub const MAX_UNPACKED: usize = 65536;

/// The most group levels one message may nest.
pub const MAX_DEPTH: usize = 4;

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
