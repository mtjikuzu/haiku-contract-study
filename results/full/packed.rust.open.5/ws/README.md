# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte (1 to 10), a length, then the value.

- Length: one byte below 128 is the length. A byte of 128 or more has its low 7 bits as a count
  (1 to 4) of length bytes that follow, most significant first. Any other count is `err toolong`.
  Type 7 holds up to 4096 bytes; every other type up to 1024.
- Types 1 to 7: plain values.
- Type 8: a group. Its value is a row of fields.
- Type 9: a packed group. Its value is the unpacked size (base-128, at most 4 bytes), then blocks
  until the value ends. A block starting with a byte below 128 is plain: that byte plus 1 bytes
  are copied. A block starting with a byte of 128 or more is a repeat: its low 7 bits plus 3 is
  the number of bytes to copy, and a base-128 distance (1 is the last byte) follows. The unpacked
  bytes must be exactly the stated size and are a row of fields. Bad packing is `err packed`.
  All packed groups in one message may state at most 65536 bytes in total, else `err toobig`.
- Type 10: a checksum of exactly 4 bytes: the sum of all raw bytes before it in the same row,
  mod 2^32, most significant byte first. A wrong checksum, or a length other than 4, is
  `err checksum`.
- Groups (types 8 and 9) may nest up to 4 deep; deeper is `err badtype`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each plain field, where START is the first eight
bytes of the value in hex, or ` TYPE:[fields]` for a group. A bad message gets `err hex`,
`err truncated`, `err toolong`, `err badtype`, `err packed`, `err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
