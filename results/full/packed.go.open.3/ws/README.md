# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte (1 to 10), one length byte, then the value. A length
byte below 128 is the length itself. A length byte of 128 or more says how many bytes of length
follow (1 to 4, most significant first). Firmware (type 7) may hold up to 4096 bytes; every other
type up to 1024.

Types:
- 1 to 7: plain fields.
- 8: a group. The value is a row of fields.
- 9: a packed group. The value is the unpacked size (base-128), then blocks until the value
  ends. A byte below 128 starts a plain block of that byte plus 1 bytes. A byte of 128 or more
  starts a repeat of its low 7 bits plus 3 bytes, from a distance (base-128) back in the
  unpacked bytes. The unpacked bytes are a row of fields. All packed groups in one message
  may unpack to 65536 bytes in total.
- 10: a checksum of exactly 4 bytes: the sum of the bytes before it in the same row.

Groups may nest up to 4 deep.

The reply is `ok`, then for each field ` TYPE:LENGTH:START`, where START is the first eight bytes
of the value in hex. A group prints as `TYPE:[fields]`. A bad message gets `err hex`,
`err truncated`, `err toolong`, `err badtype`, `err packed`, `err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
