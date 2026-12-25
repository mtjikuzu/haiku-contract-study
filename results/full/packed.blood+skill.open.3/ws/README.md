# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is one type byte (1 to 10), one length, then the value.
The length is one byte below 128, or a byte of 128 or more whose low 7 bits say how many
big-endian length bytes follow (1 to 4). Firmware fields (type 7) may hold up to 4096 bytes; every
other type up to 1024.

Types:

- 1 to 7: a plain field.
- 8: a group. The value is itself a row of fields.
- 9: a packed group. The value starts with the unpacked size (base-128, at most 4 bytes), then
  blocks. A byte below 128 starts a plain block that copies that byte plus 1 bytes. A byte of 128
  or more starts a repeat of its low 7 bits plus 3 bytes, from a distance (base-128) back in the
  unpacked bytes; the copy may overlap the bytes it produces. The unpacked bytes are a row of
  fields. All packed groups in one message together may unpack to at most 65536 bytes.
- 10: a checksum of exactly 4 bytes: the sum of all bytes before it in its row, mod 2^32, most
  significant byte first.

Groups may nest up to 4 deep.

The reply is `ok`, then ` TYPE:LENGTH:START` for each plain field, where START is the first eight
bytes of the value in hex. A group prints as `TYPE:[...]` with its fields separated by single
spaces. A bad message gets `err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed`,
`err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
