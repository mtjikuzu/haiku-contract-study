# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is a type byte (1 to 10), a length, then the value.

- **Length.** A length byte below 128 is the length. A byte of 128 or more says how many length
  bytes follow in its low 7 bits (1 to 4, most significant first). Any other count is `err toolong`.
  Type 7 (firmware) may hold up to 4096 bytes; every other type up to 1024. More is `err toolong`.
- **Type 8, group.** The value is a row of fields.
- **Type 9, packed group.** The value starts with the unpacked size, then blocks until the value
  ends. A block starting with a byte below 128 is plain: that byte plus 1 bytes follow and are
  copied. A block starting with a byte of 128 or more is a repeat: its low 7 bits plus 3 is how many
  bytes to repeat, and a distance follows (1 is the last unpacked byte). A repeat may overlap the
  bytes it produces. The unpacked bytes are a row of fields. The size and the distance are
  base-128 numbers: 7 bits per byte, lowest first, the top bit set on every byte but the last, at
  most 4 bytes. Bad packing, including a size that does not match, is `err packed`.
  All packed groups in one message together may unpack to at most 65536 bytes, counted by the size
  each one states; more is `err toobig`.
- **Type 10, checksum.** Exactly 4 bytes: the sum of all bytes before this field in the same row,
  modulo 2^32, most significant byte first. A wrong checksum, or one that is not 4 bytes, is
  `err checksum`.

Groups may nest up to 4 deep; deeper is `err badtype`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex. A group is printed as `TYPE:[...]` with its fields separated by single spaces.
A bad message gets `err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed`,
`err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
