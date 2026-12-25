# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte, one length byte, then the value.

- Length: a byte below 128 is the length. A byte of 128 or more has its low 7 bits as a count
  (1 to 4) of length bytes that follow, most significant first. Any other count is `err toolong`.
  Type 7 (firmware) may hold up to 4096 bytes; every other type up to 1024.
- Types 1 to 7 are plain values. Type 8 is a group: its value is a row of fields.
- Type 9 is a packed group. Its value is the unpacked size (base 128), then blocks until the value
  ends. A block starting below 128 is plain: that byte plus 1 bytes are copied. A block starting at
  128 or more is a repeat of its low 7 bits plus 3 bytes, from the distance given next (base 128,
  1 = last byte); a repeat may overlap the bytes it produces. The unpacked bytes are a row.
  Bad packing, or a size that does not match, is `err packed`. All packed groups in one message
  together may unpack to at most 65536 bytes, counted by the size each one states; more is
  `err toobig`.
- Type 10 is a checksum: exactly 4 bytes, the sum of all bytes before it in the same row, modulo
  2^32, most significant byte first. A wrong checksum, or one not 4 bytes long, is `err checksum`.
- Groups may nest 4 deep; a deeper group is `err badtype`.

The reply is `ok`, then ` FIELD` for each field. A plain field prints as `TYPE:LENGTH:START`, where
START is the first eight bytes of the value in hex. A group, of type 8 or 9, prints as
`TYPE:[FIELDS]`, with its fields separated by single spaces. Bad messages get `err hex`,
`err truncated`, `err toolong`, `err badtype`, `err packed`, `err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
