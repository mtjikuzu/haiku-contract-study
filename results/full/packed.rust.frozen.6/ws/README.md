# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte, one length, then the value.

- Length: a byte below 128 is the length. A byte of 128 or more has its low 7 bits as the count of
  length bytes that follow (1 to 4, most significant first). Any other count is `err toolong`.
- Types 1 to 7 are data. Type 7 (firmware) may hold up to 4096 bytes, every other type up to 1024.
- Type 8 is a group: its value is a row of fields.
- Type 9 is a packed group. Its value is the unpacked size (base-128), then blocks. A block that
  starts below 128 is plain: that byte plus 1 bytes are copied. A block that starts at 128 or more
  is a repeat of its low 7 bits plus 3 bytes, from a base-128 distance back (1 is the last byte);
  it may overlap the bytes it produces. The unpacked bytes must match the stated size and are a
  row of fields. Bad packing is `err packed`. All packed groups in one message may unpack to at
  most 65536 bytes in total, else `err toobig`.
- Type 10 is a checksum of exactly 4 bytes: the sum of every byte earlier in its row, most
  significant byte first. Wrong, or not 4 bytes, is `err checksum`.
- Groups may nest up to 4 deep. Deeper is `err badtype`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex. A group prints as `TYPE:[fields]`. A bad message gets one of `err hex`,
`err truncated`, `err toolong`, `err badtype`, `err packed`, `err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
