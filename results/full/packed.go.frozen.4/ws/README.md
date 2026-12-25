# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte, one length, then the value.

- Length: a byte below 128 is the length. A byte of 128 or more has its low 7 bits as the count
  (1 to 4) of length bytes that follow, most significant first. Any other count is `err toolong`.
- Types 1 to 7 are plain fields. Type 7 (firmware) may hold up to 4096 bytes; every other type up
  to 1024.
- Type 8 is a group: its value is a row of fields, printed as `8:[...]`.
- Type 9 is a packed group, printed as `9:[...]`. Its value starts with the unpacked size, a
  base-128 number (7 bits per byte, lowest first, top bit set on all but the last, at most 4
  bytes). Blocks follow until the value ends. A byte below 128 starts a plain block: that byte
  plus 1 bytes are copied. A byte of 128 or more starts a repeat: its low 7 bits plus 3 is how
  many bytes to repeat, from the base-128 distance that follows (1 is the last byte). A repeat may
  overlap the bytes it produces. The unpacked bytes are a row of fields. Bad packing, or an
  unpacked size that does not match, is `err packed`.
- All packed groups in one message together may unpack to at most 65536 bytes, counted by their
  stated sizes: more is `err toobig`.
- Type 10 is a checksum: exactly 4 bytes, the sum of all bytes before it in its row (mod 2^32),
  most significant byte first. A wrong checksum, or a length other than 4, is `err checksum`.
- Groups may nest up to 4 deep; deeper, or any type other than 1 to 10, is `err badtype`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each plain field, where START is the first eight
bytes of the value in hex, and ` TYPE:[...]` for each group. A bad message gets `err hex`,
`err truncated`, `err toolong`, `err badtype`, `err packed`, `err toobig` or `err checksum`. A
message with several faults gets one of the matching errors.

`./check` builds the program and runs the cases in `cases/`.
