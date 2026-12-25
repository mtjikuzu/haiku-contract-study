# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is one type byte (1 to 10), a length, then the value.

- Length: one byte below 128 is the length itself. A byte of 128 or more has its low 7 bits as the
  count of length bytes that follow (1 to 4, most significant first). Any other count is `err toolong`.
- Types 1 to 6 hold up to 1024 bytes, type 7 (firmware) up to 4096. More is `err toolong`.
- Type 8 is a group: its value is a row of fields, printed `8:[...]`.
- Type 9 is a packed group, printed `9:[...]`. Its value starts with the unpacked size, then blocks:
  a byte below 128 starts a plain block of that byte plus 1 bytes, copied as they are; a byte of 128
  or more starts a repeat of its low 7 bits plus 3 bytes, from the distance given by the number that
  follows (1 is the last unpacked byte; a repeat may overlap the bytes it produces). Sizes and
  distances are base-128 numbers of at most 4 bytes, lowest 7 bits first. Bad packing or a size
  mismatch is `err packed`. All packed groups in one message together may unpack to at most 65536
  bytes; more is `err toobig`, counted from the sizes they state.
- Type 10 is a checksum: exactly 4 bytes, the sum of all bytes before it in the same row, most
  significant byte first. A wrong sum, or a length other than 4, is `err checksum`.
- Groups may nest up to 4 deep. Deeper is `err badtype`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex. A group prints its row instead of a length and value. A bad message gets
`err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed`, `err toobig` or
`err checksum`.

`./check` builds the program and runs the cases in `cases/`.
