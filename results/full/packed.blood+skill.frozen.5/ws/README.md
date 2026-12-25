# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte (1 to 10), one length byte, then the value.

- Length: a byte below 128 is the length. A byte of 128 or more has its low 7 bits as a count
  (1 to 4) of length bytes that follow, most significant first. Any other count is `err toolong`.
  A value may hold up to 1024 bytes, or 4096 for type 7 (firmware).
- Types 1 to 7 are plain values.
- Type 8 is a group. Its value is a row of fields, printed as `8:[...]`.
- Type 9 is a packed group, printed as `9:[...]`. Its value starts with the unpacked size as a
  base-128 number (7 bits a byte, lowest first, top bit set on every byte but the last, at most 4
  bytes), then blocks until the value ends. A byte below 128 starts a plain block: that byte plus 1
  bytes are copied. A byte of 128 or more starts a repeat: its low 7 bits plus 3 is how many bytes
  to repeat, and a base-128 distance follows (1 is the last unpacked byte). A repeat may overlap the
  bytes it produces. The unpacked bytes are a row of fields. All packed groups in one message may
  unpack to at most 65536 bytes together (`err toobig`).
- Type 10 is a checksum: exactly 4 bytes, the sum of all bytes before it in the same row, modulo
  2^32, most significant byte first.
- Groups may nest up to 4 deep; deeper is `err badtype`.

The reply is `ok`, then one entry per field: ` TYPE:LENGTH:START`, where START is the first eight
bytes of the value in hex (groups print as above). A bad message gets `err hex`, `err truncated`,
`err toolong`, `err badtype`, `err packed`, `err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
