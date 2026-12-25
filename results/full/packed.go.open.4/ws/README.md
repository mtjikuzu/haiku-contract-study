# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is one type byte (1 to 10), one length, then the value.

- **Length.** A length byte below 128 is the length. A byte of 128 or more says how many
  big-endian bytes of length follow (1 to 4); any other count is `err toolong`.
- **Limits.** Type 7 (firmware) may hold up to 4096 bytes; every other type up to 1024.
- **Types 1 to 7.** Plain values.
- **Type 8, group.** The value is itself a row of fields.
- **Type 9, packed group.** The value starts with the unpacked size (base-128), then blocks
  until the value ends. A block whose first byte is below 128 is plain: that byte plus 1 bytes
  are copied. A block whose first byte is 128 or more is a repeat: its low 7 bits plus 3 is the
  number of bytes to repeat, and a base-128 distance follows (1 is the last unpacked byte). A
  repeat may overlap the bytes it produces. The unpacked bytes are a row of fields. Packing
  errors, including a size mismatch, are `err packed`.
- **Type 10, checksum.** Exactly 4 bytes: the sum of every byte before this field in the same
  row (type and length bytes included), modulo 2^32, most significant byte first. A wrong sum,
  or a length other than 4, is `err checksum`.
- **Limits on groups.** Groups of either kind may nest up to 4 deep; deeper is `err badtype`.
  All packed groups in one message together may unpack to at most 65536 bytes, counted by the
  size each one states; more is `err toobig`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each leaf field, where START is the first eight
bytes of the value in hex. A group prints as `TYPE:[...]` with its fields separated by single
spaces, e.g. `8:[1:2:aabb 2:0:]`. A bad message gets `err hex`, `err truncated`, `err toolong`,
`err badtype`, `err packed`, `err toobig` or `err checksum`. When a message has several faults,
the first one met while reading it is reported.

`./check` builds the program and runs the cases in `cases/`.
