# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is one type byte (1 to 10), one length, then the value.
The length is one byte from 0 to 127, or a byte from 128 to 131 whose low 7 bits give how many
bytes of length follow (1 to 4, most significant first). Values of type 7 (firmware) may be up
to 4096 bytes; every other type up to 1024.

Types:

- 1 to 7: plain values.
- 8: a group. The value is a row of fields.
- 9: a packed group. The value starts with the unpacked size, then blocks. A block that starts
  with a byte below 128 is plain: that byte plus 1 bytes follow and are copied. A block that
  starts with a byte of 128 or more repeats: its low 7 bits plus 3 is the count, and a number
  gives the distance back into the unpacked bytes (1 is the last byte). Numbers are base-128,
  lowest 7 bits first, at most 4 bytes. The unpacked bytes are a row of fields. All packed
  groups in one message together may unpack to at most 65536 bytes.
- 10: a checksum of exactly 4 bytes: the sum of all bytes before it in the same row, most
  significant byte first.

Groups may nest up to 4 deep.

The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex. A group prints as `TYPE:[...]` with its fields inside. Errors:
`err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed`, `err toobig` or
`err checksum`.

`./check` builds the program and runs the cases in `cases/`.
