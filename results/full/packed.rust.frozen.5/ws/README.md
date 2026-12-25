# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is a type byte, a length, then the value.

- Types 1 to 7 are plain fields. Type 7 (firmware) may hold up to 4096 bytes; every other type up to 1024.
- Type 8 is a group. Its value is a row of fields, printed as `8:[...]`.
- Type 9 is a packed group, printed as `9:[...]`. Its value starts with the unpacked size, then blocks
  until the value ends. A byte below 128 starts a plain block: that byte plus 1 bytes are copied.
  A byte of 128 or more starts a repeat: its low 7 bits plus 3 bytes are copied from `distance` bytes back
  (overlap allowed). Sizes and distances are base-128 numbers, lowest 7 bits first, at most 4 bytes.
  All packed groups in one message together may unpack to at most 65536 bytes.
- Type 10 is a checksum of exactly 4 bytes: the sum (mod 2^32) of every byte before it in the same row,
  most significant byte first.
- Groups may nest up to 4 deep.

A length byte below 128 is the length itself. A byte of 128 or more says how many length bytes
follow (1 to 4, most significant first).

The reply is `ok`, then ` TYPE:LENGTH:START` for each plain field, where START is the first eight
bytes of the value in hex. A bad message gets `err hex`, `err truncated`, `err toolong`, `err badtype`,
`err packed`, `err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
