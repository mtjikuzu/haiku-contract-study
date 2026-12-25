# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is a type byte, a length, then the value.

- Length: a byte below 128 is the length. A byte of 128 or more has its low 7 bits set to the number
  of length bytes that follow (1 to 4, most significant first). Any other count is `err toolong`.
- Types 1 to 7 are plain values. Type 7 may hold up to 4096 bytes; every other type up to 1024.
- Type 8 is a group: its value is a row of fields.
- Type 9 is a packed group. Its value starts with the unpacked size, then blocks. A block that
  starts with a byte below 128 is plain: that byte plus 1 bytes are copied. A block that starts with
  a byte of 128 or more repeats: its low 7 bits plus 3 is the number of bytes, and a number follows
  giving the distance back in the unpacked bytes (1 is the last byte). The unpacked bytes are a row
  of fields. Numbers are base 128, lowest 7 bits first, at most 4 bytes. Bad packing is `err packed`.
  All packed groups in one message may unpack to at most 65536 bytes in total, by their stated sizes,
  or the reply is `err toobig`.
- Type 10 is a checksum: exactly 4 bytes, the sum of the bytes before it in its row (mod 2^32), most
  significant byte first. A wrong value, or a length other than 4, is `err checksum`.
- Groups of either kind may nest up to 4 deep. Deeper is `err badtype`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each plain field, where START is the first eight
bytes of the value in hex. A group prints as `TYPE:[fields]`, its fields separated by single spaces.
A bad message gets `err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed`,
`err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
