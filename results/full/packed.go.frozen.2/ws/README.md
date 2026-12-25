# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte, one length, then the value.

- Types 1 to 7 are plain values. Type 7 (firmware) may be up to 4096 bytes; every other type up
  to 1024.
- Type 8 is a group. Its value is itself a row of fields.
- Type 9 is a packed group. Its value starts with the unpacked size (base-128, at most 4 bytes),
  then blocks until the value ends. A block whose first byte is below 128 is plain: that byte
  plus 1 bytes follow and are copied. A block whose first byte is 128 or more is a repeat: its
  low 7 bits plus 3 is the count, and a base-128 distance (1 is the last unpacked byte) follows.
  A repeat may run into the bytes it is producing. The unpacked bytes are a row of fields.
- Type 10 is a checksum: exactly 4 bytes, the sum of every byte before it in the same row,
  most significant byte first.

A length byte of 128 or more gives the length in the next N bytes, most significant first, where
N is its low 7 bits (1 to 4). Any other N is `err toolong`.

Groups may nest up to 4 deep. All packed groups in one message together may unpack to at most
65536 bytes, counted by the size each one states.

The reply is `ok`, then ` TYPE:LENGTH:START` for each plain field, where START is the first eight
bytes of the value in hex. A group prints as `TYPE:[fields]`, with the inner fields separated by
single spaces. A bad message gets `err hex`, `err truncated`, `err toolong`, `err badtype`,
`err packed`, `err toobig` or `err checksum`. A checksum field whose length is not 4 is
`err checksum`.

Each read from the message takes at most 1024 bytes (see `contract.go`); longer values are read
in pieces.

`./check` builds the program and runs the cases in `cases/`.
