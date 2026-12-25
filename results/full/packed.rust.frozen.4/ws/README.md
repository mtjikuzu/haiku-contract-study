# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte, one length, then the value. The length is one byte
(0 to 127), or a byte of 128 or more whose low 7 bits give how many length bytes follow (1 to 4,
most significant first). Types:

- 1 to 7: data. Type 7 may hold up to 4096 bytes; every other type up to 1024.
- 8: a group. Its value is a row of fields.
- 9: a packed group. Its value is the unpacked size (base-128, lowest group first), then blocks.
  A byte below 128 starts a literal block of that byte plus 1 bytes. A byte of 128 or more starts
  a repeat of its low 7 bits plus 3 bytes, followed by a base-128 distance back (1 is the last
  byte). The unpacked bytes are a row of fields.
- 10: a checksum of exactly 4 bytes: the sum of the bytes before it in the same row, mod 2^32.

Groups nest up to 4 deep. All packed groups in one message may unpack to 65536 bytes in total.

The reply is `ok`, then a field as `TYPE:LENGTH:START` for each one, where START is the first eight
bytes of the value in hex. A group prints as `TYPE:[fields]`. A bad message gets `err hex`,
`err truncated`, `err toolong`, `err badtype`, `err packed`, `err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
