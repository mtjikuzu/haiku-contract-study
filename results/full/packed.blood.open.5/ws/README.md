# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is a type byte, a length, then the value.

- Types 1 to 7 are plain fields. Type 7 (firmware) may hold up to 4096 bytes; every other type up
  to 1024.
- Type 8 is a group. Its value is a row of fields, printed as `8:[...]`.
- Type 9 is a packed group, printed as `9:[...]`. Its value starts with the unpacked size, then
  blocks. A block that starts with a byte below 128 is plain: that byte plus 1 bytes are copied.
  A block that starts with a byte of 128 or more repeats: its low 7 bits plus 3 is the count, and
  a number follows giving the distance back in the unpacked bytes (1 is the last byte). Sizes and
  distances are base-128 numbers, lowest 7 bits first, at most 4 bytes.
- Type 10 is a checksum: 4 bytes, the sum of the bytes before it in the same row, modulo 2^32,
  most significant byte first.

The length is one byte below 128, or 128 plus the number of bytes (1 to 4) that hold the length,
most significant first.

Groups may nest up to 4 deep. All packed groups in one message may unpack to at most 65536 bytes
in total.

The reply is `ok`, then ` TYPE:LENGTH:START` for each plain field, where START is the first eight
bytes of the value in hex. A group prints its fields inside the brackets. A bad message gets
`err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed`, `err toobig` or
`err checksum`.

`./check` builds the program and runs the cases in `cases/`.
