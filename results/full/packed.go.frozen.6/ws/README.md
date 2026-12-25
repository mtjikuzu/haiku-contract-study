# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is one type byte (1 to 10), one length, then the value.
A length byte below 128 is the length itself. A length byte of 128 or more says, in its low 7 bits,
how many big-endian length bytes follow (1 to 4); any other count is `err toolong`. A value may be
up to 1024 bytes, or 4096 for firmware (type 7).

The types are:

- 1 to 7: plain fields.
- 8: a group. The value is itself a row of fields.
- 9: a packed group. The value starts with the unpacked size, a base-128 number (7 bits per byte,
  lowest first, top bit set on every byte but the last, at most 4 bytes). Then come blocks until the
  value ends. A block whose first byte is below 128 is plain: that byte plus 1 bytes are copied as
  they are. A block whose first byte is 128 or more is a repeat: its low 7 bits plus 3 is the number
  of bytes to repeat, then a base-128 distance follows (1 is the last unpacked byte). A repeat may
  overlap the bytes it produces. The unpacked bytes are a row of fields.
- 10: a checksum. Exactly 4 bytes: the sum of all bytes before this field in the same row, most
  significant byte first, modulo 2^32.

Groups may nest up to 4 deep. All packed groups in one message may unpack to at most 65536 bytes
in total, counted by the size each one states.

The reply is `ok`, then ` TYPE:LENGTH:START` for each plain field, where START is the first eight
bytes of the value in hex. A group prints as `TYPE:[...]` with its fields separated by single
spaces. A bad message gets `err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed`,
`err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
