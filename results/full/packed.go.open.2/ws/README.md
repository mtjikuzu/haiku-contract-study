# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is one type byte, one length, then the value.

- Types 1 to 7 are plain values. Type 7 (firmware) may hold up to 4096 bytes; the others up to 1024.
- Type 8 is a group. Its value is a row of fields, printed as `8:[...]`.
- Type 9 is a packed group, printed as `9:[...]`. Its value is the unpacked size (base-128), then
  blocks. A block that starts below 128 is a literal: that byte plus 1 bytes are copied. A block
  that starts at 128 or more is a repeat: its low 7 bits plus 3 bytes are copied from `distance`
  bytes back (base-128, 1 is the last byte); the copy may overlap the bytes it produces. The
  unpacked bytes are a row of fields. All packed groups in one message may unpack to 65536 bytes
  in total.
- Type 10 is a checksum: 4 bytes, the sum of all bytes before it in the same row, most significant
  byte first.

A length byte below 128 is the length. A length byte of 128 or more has its low 7 bits as the
count of length bytes that follow (1 to 4, most significant first).

Groups may nest up to 4 deep.

The reply is `ok`, then ` TYPE:LENGTH:START` for each scalar field, where START is the first eight
bytes of the value in hex, and ` TYPE:[...]` for each group. A bad message gets `err hex`,
`err truncated`, `err toolong`, `err badtype`, `err packed`, `err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
