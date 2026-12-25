# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte (1 to 10), one length, then the value.

- **Length.** A length byte below 128 is the length. A byte of 128 or more gives the byte count
  of the length in its low 7 bits (1 to 4 bytes, most significant first). Any other count is `err toolong`.
  Type 7 may hold up to 4096 bytes and every other type up to 1024.
- **Type 8, group.** The value is a row of fields.
- **Type 9, packed group.** The value is the unpacked size, then blocks. A block starting with a byte
  below 128 is copied: that byte plus 1 bytes follow. A block starting with a byte of 128 or more
  repeats earlier output: its low 7 bits plus 3 is the count, then a distance (1 is the last byte)
  gives where to start. The unpacked bytes are a row of fields. Sizes and distances are base-128
  numbers, lowest 7 bits first, with at most 4 bytes. Bad packing, or a size that does not match, is
  `err packed`. All packed groups in one message may unpack to 65536 bytes in total, or the reply is `err toobig`.
- **Type 10, checksum.** Exactly 4 bytes: the sum of the bytes of the row before it, most significant
  byte first, taken modulo 2^32. A wrong sum, or a length other than 4, is `err checksum`.

Groups may nest up to 4 deep. A deeper group is `err badtype`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex. A group is printed as `TYPE:[fields]`, with its fields separated by single spaces.
A bad message gets `err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed`,
`err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
