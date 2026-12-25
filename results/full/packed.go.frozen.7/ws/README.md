# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte, one length, then the value. The reply is `ok`, then
` TYPE:LENGTH:START` for each field, where START is the first eight bytes of the value in hex.

- Length: a byte below 128 is the length. A byte of 128 or more has its low 7 bits as the number
  of length bytes that follow (1 to 4, most significant first); any other count is `err toolong`.
- Types 1 to 7 hold up to 1024 bytes; type 7 (firmware) holds up to 4096.
- Type 8 is a group. Its value is a row of fields, printed as `8:[...]`.
- Type 9 is a packed group, printed as `9:[...]`. Its value is the unpacked size (base-128), then
  blocks: a byte below 128 is a plain block of that byte plus 1 bytes; a byte of 128 or more is a
  repeat of its low 7 bits plus 3 bytes, from a base-128 distance back (1 is the last byte). The
  unpacked bytes are a row of fields. Bad packing is `err packed`. All packed groups in one
  message may unpack to at most 65536 bytes in total, else `err toobig`.
- Type 10 is a checksum: 4 bytes, the sum of the bytes before it in its row. Wrong is
  `err checksum`.
- Groups may nest up to 4 deep; deeper is `err badtype`.

A bad message gets `err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed`,
`err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
