# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte (1 to 10), one length header, then the value.

- Length header: a byte below 128 is the length (0 to 127). A byte of 128 or more says in its low
  7 bits how many bytes of length follow (1 to 4, most significant byte first); any other count is
  `err toolong`.
- Maximum value length: type 7 (firmware) may hold 4096 bytes, every other type 1024. More is
  `err toolong`.
- Type 8 is a group: its value is a row of fields, printed `8:[...]` with the inner fields separated
  by single spaces.
- Type 9 is a packed group, printed `9:[...]`. Its value starts with the unpacked size (base-128),
  then blocks until the value ends. A block whose first byte is below 128 is plain: that byte plus 1
  bytes follow, copied as they are. A block whose first byte is 128 or more is a repeat: its low 7
  bits plus 3 is how many bytes to copy, and a base-128 distance follows (1 is the last unpacked
  byte); the copy may overlap the bytes it produces. Base-128 numbers take at most 4 bytes. Bad
  packing, or unpacked bytes that do not match the stated size, is `err packed`.
- All packed groups in one message may unpack to 65536 bytes together, by the size each states.
  More is `err toobig`.
- Type 10 is a checksum: exactly 4 bytes, the sum (mod 2^32) of all bytes before it in the same row,
  most significant byte first. A wrong checksum, or a length other than 4, is `err checksum`.
- Groups may sit inside each other up to 4 deep; deeper is `err badtype`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex (groups print their contents instead). A bad message gets one error:
`err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed`, `err toobig` or
`err checksum`.

`./check` builds the program and runs the cases in `cases/`.
