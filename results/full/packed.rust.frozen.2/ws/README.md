# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte (1 to 10), a length, then the value. The length is one
byte (0 to 127), or a byte of 128 or more whose low 7 bits give how many length bytes follow
(1 to 4, most significant first). Any other count is `err toolong`. Firmware fields (type 7) may
hold up to 4096 bytes; every other type up to 1024.

Types and their values:

- 1 to 7: plain bytes.
- 8: a group. Its value is a row of fields, printed as `8:[...]`.
- 9: a packed group, printed as `9:[...]`. The value starts with the unpacked size, a base-128 number
  (7 bits per byte, lowest first, top bit set on all but the last byte, at most 4 bytes). Then come
  blocks until the value ends. A byte below 128 starts a plain block: that byte plus 1 bytes are copied.
  A byte of 128 or more starts a repeat: its low 7 bits plus 3 is the number of bytes to copy, and a
  base-128 distance follows (1 is the last unpacked byte). A repeat may overlap the bytes it produces.
  The unpacked bytes must be exactly the stated size and form a row of fields. Otherwise `err packed`.
  All packed groups in one message together may unpack to at most 65536 bytes, counted by their stated
  sizes; more is `err toobig`.
- 10: a checksum of exactly 4 bytes: the sum of the bytes before it in the same row, most significant
  byte first. A wrong checksum, or one that is not 4 bytes, is `err checksum`.

Groups and packed groups may nest up to 4 levels deep; deeper is `err badtype`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each plain field, where START is the first eight bytes
of the value in hex, and ` TYPE:[...]` for each group. A bad message gets `err hex`, `err truncated`,
`err toolong`, `err badtype`, `err packed`, `err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
