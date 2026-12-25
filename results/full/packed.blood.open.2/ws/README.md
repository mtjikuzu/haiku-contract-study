# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is a type byte, a length, then the value.

- **Type** (1 to 10): 1 to 7 are plain fields. 8 is a group and 9 a packed group, whose values are
  rows of fields themselves. 10 is a checksum.
- **Length**: a byte from 0 to 127 is the length. A byte of 128 or more says how many bytes of
  length follow (1 to 4, most significant byte first). Any other count is `err toolong`.
  Firmware fields (type 7) may hold up to 4096 bytes, every other type up to 1024.
- **Group** (type 8): the value is a row, printed as `8:[...]`.
- **Packed group** (type 9): the value starts with the unpacked size, then holds blocks until the
  value ends. A block starting with a byte below 128 is plain: that byte plus 1 bytes are copied.
  A block starting with a byte of 128 or more is a repeat of its low 7 bits plus 3 bytes, starting
  `distance` bytes back in the unpacked bytes (1 is the last byte); the repeat may overlap the bytes
  it makes. The size and the distance are base-128 numbers, lowest 7 bits first, at most 4 bytes.
  The unpacked bytes are a row of fields, printed as `9:[...]`.
- **Checksum** (type 10): exactly 4 bytes, the sum of all bytes before it in the same row (mod 2^32),
  most significant byte first.

Groups may nest up to 4 deep. All packed groups in one message together may unpack to at most
65536 bytes.

The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex. A group prints as `TYPE:[fields]`, with its fields separated by single spaces.
A bad message gets one of `err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed`,
`err toobig` or `err checksum`. If a message has several faults, any one of the matching errors may
be reported.

`./check` builds the program and runs the cases in `cases/`.
