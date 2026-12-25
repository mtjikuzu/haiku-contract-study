# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte (1 to 10), one length field, then the value.

- Length: a byte below 128 is the length. A byte of 128 or more says how many length bytes follow
  (1 to 4, most significant first). Any other count is `err toolong`. Type 7 (firmware) may hold up
  to 4096 bytes; every other type, up to 1024.
- Type 8 is a group. Its value is a row of fields, printed as `8:[...]`.
- Type 9 is a packed group, printed as `9:[...]`. Its value is the unpacked size (base-128), then
  blocks. A byte below 128 starts a plain block: that byte plus 1 literal bytes follow. A byte of
  128 or more starts a repeat: its low 7 bits plus 3 is the count, then a base-128 distance (1 is the
  last unpacked byte) says where to copy from. Repeats may overlap their own output. The unpacked
  bytes are a row of fields. Bad packing, or an unpacked size that does not match, is `err packed`.
- All packed groups in one message together may unpack to at most 65536 bytes (`err toobig`). The
  size each group states counts, even if its blocks are bad.
- Type 10 is a checksum: 4 bytes, the sum of the bytes before it in its row (mod 2^32), most
  significant byte first. A wrong sum, or a length other than 4, is `err checksum`.
- Groups may nest 4 deep. Deeper is `err badtype`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex. A bad message gets `err hex`, `err truncated`, `err toolong`, `err badtype`,
`err packed`, `err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
