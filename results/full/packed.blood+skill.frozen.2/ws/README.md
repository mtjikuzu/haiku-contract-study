# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is a type byte, a length, then the value.

- Types 1 to 7 are plain values. Type 7 (firmware) may hold up to 4096 bytes; the other types up to 1024.
- Type 8 is a group. Its value is a row of fields, printed as `8:[...]`.
- Type 9 is a packed group. Its value starts with the unpacked size (base 128), then holds blocks
  (plain or repeat) that unpack to a row of fields, printed as `9:[...]`.
- Type 10 is a checksum: 4 bytes, the sum of all earlier bytes in the same row, most significant byte first.

A length byte below 128 is the length. Otherwise its low 7 bits give how many big-endian length bytes
follow (1 to 4). Groups and packed groups may nest up to 4 deep. All packed groups in one message
may unpack to at most 65536 bytes in total.

The reply is `ok`, then ` TYPE:LENGTH:START` for each plain field, where START is the first eight
bytes of the value in hex. Groups print their fields inside brackets, separated by single spaces.
A bad message gets `err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed`,
`err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
