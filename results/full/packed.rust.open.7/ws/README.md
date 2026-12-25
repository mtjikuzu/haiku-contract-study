# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is one type byte (1 to 10), one length, then the value.
The length is one byte (0 to 127), or a byte from 128 to 131 whose low 7 bits say how many
length bytes follow (1 to 4, most significant first). Any other count is `err toolong`.
Firmware fields (type 7) may hold up to 4096 bytes; every other type up to 1024.

Types:
- 1 to 7: plain fields.
- 8: a group. The value is a row of fields, printed as `8:[...]`.
- 9: a packed group. The value starts with the unpacked size (base-128, at most 4 bytes), then
  blocks until the value ends. A block starting with a byte below 128 copies that byte plus 1 bytes
  as they are. A block starting with a byte of 128 or more repeats: its low 7 bits plus 3 is the
  count, and a base-128 distance follows (1 is the last unpacked byte; a repeat may overlap what it
  produces). The unpacked bytes are a row of fields, printed as `9:[...]`.
- 10: a checksum of exactly 4 bytes: the sum of all bytes before this field in its row, modulo 2^32,
  most significant byte first.

Groups of either kind may nest up to 4 deep. All packed groups in one message together may unpack
to at most 65536 bytes, counted from the sizes they state.

The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex. A group prints as above. A bad message gets `err hex`, `err truncated`,
`err toolong`, `err badtype`, `err packed`, `err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
