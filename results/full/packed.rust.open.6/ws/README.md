# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is one type byte, one length, then the value.

- Types 1 to 7 are plain fields. Type 7 (firmware) may hold up to 4096 bytes; the others up to 1024.
- Type 8 is a group. Its value is a row of fields.
- Type 9 is a packed group. Its value is a base-128 unpacked size, then blocks until the value ends.
  A block whose first byte is below 128 is plain: that byte plus 1 bytes are copied. A block whose
  first byte is 128 or more is a repeat: its low 7 bits plus 3 is the number of bytes to repeat, and
  a base-128 distance follows (1 is the last unpacked byte). The unpacked bytes are a row of fields.
  All packed groups in one message together may unpack to at most 65536 bytes.
- Type 10 is a checksum: exactly 4 bytes, the sum of all bytes before it in its row, most significant
  byte first.

A length byte below 128 is the length. A length byte of 128 or more has its low 7 bits as the number
of length bytes that follow (1 to 4, most significant first). Groups may nest up to 4 deep.

The reply is `ok`, then ` TYPE:LENGTH:START` for each plain field, where START is the first eight
bytes of the value in hex. A group prints as `TYPE:[fields]`, with its inner fields separated by
single spaces. A bad message gets `err hex`, `err truncated`, `err toolong`, `err badtype`,
`err packed`, `err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
