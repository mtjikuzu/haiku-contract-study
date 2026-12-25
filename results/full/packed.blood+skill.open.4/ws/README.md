# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte, one length, then the value.

- Types 1 to 7 are plain fields. Type 7 (firmware) may hold up to 4096 bytes; every other type up
  to 1024.
- Type 8 is a group. Its value is a row of fields.
- Type 9 is a packed group. Its value is the unpacked size (base-128, at most 4 bytes), then blocks
  until the value ends. A byte below 128 starts a plain block: that byte plus 1 bytes are copied.
  A byte of 128 or more starts a repeat: its low 7 bits plus 3 bytes are copied from `distance`
  bytes back (base-128, at most 4 bytes, 1 is the last byte). The unpacked bytes are a row of fields.
- Type 10 is a checksum: exactly 4 bytes, the sum of all bytes before it in the same row, modulo
  2^32, most significant byte first.

A length byte of 128 or more gives the length in the following bytes instead: its low 7 bits say
how many (1 to 4), most significant byte first.

Groups may nest up to 4 deep. All packed groups in one message may unpack to at most 65536 bytes
in total.

The reply is `ok`, then one entry per field. A plain field prints as ` TYPE:LENGTH:START`, where
START is the first eight bytes of the value in hex. A group prints as ` 8:[...]` and a packed group
as ` 9:[...]`, with the inner fields separated by single spaces.

A bad message gets one error: `err hex`, `err truncated`, `err toolong`, `err badtype`,
`err checksum`, `err packed` or `err toobig`.

`./check` builds the program and runs the cases in `cases/`.
