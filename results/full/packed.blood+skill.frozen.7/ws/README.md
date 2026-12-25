# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte (1 to 10), one length, then the value. A length byte
below 128 is the length. A byte of 128 or more says how many length bytes follow (1 to 4, most
significant first). Types 1 to 7 are plain fields, up to 4096 bytes for type 7 and 1024 for the
others. Type 8 is a group whose value is a row of fields. Type 9 is a packed group: its value is
the unpacked size in base-128, then blocks that unpack to a row of fields. Type 10 is a checksum:
4 bytes, the sum of the bytes before it in its row.

The reply is `ok`, then ` TYPE:LENGTH:START` for each plain field, where START is the first eight
bytes of the value in hex. A group prints as `TYPE:[fields]`, with its fields separated by spaces.
A bad message gets `err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed`,
`err toobig` or `err checksum`. Groups nest up to 4 deep, and all packed groups in one message
may unpack to 65536 bytes in total.

`./check` builds the program and runs the cases in `cases/`.
