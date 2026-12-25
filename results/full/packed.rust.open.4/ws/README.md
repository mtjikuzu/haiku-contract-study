# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte (1 to 10), one length, then the value.
The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex. A bad message gets `err hex`, `err truncated`, `err toolong` or `err badtype`.

- Length: a byte below 128 is the length. A byte of 128 or more means its low 7 bits count the
  length bytes that follow (1 to 4, most significant first); any other count is `err toolong`.
  Type 7 (firmware) may hold up to 4096 bytes, every other type up to 1024.
- Type 8 is a group: its value is a row of fields, printed as `8:[...]`.
- Type 9 is a packed group, printed as `9:[...]`. Its value is the unpacked size (base 128), then
  blocks. A byte below 128 starts a plain block of that byte plus 1 bytes. A byte of 128 or more
  starts a repeat of its low 7 bits plus 3 bytes, from the distance given by the number after it
  (1 is the last byte). The unpacked bytes are a row of fields. Bad packing is `err packed`.
  All packed groups in a message may unpack to 65536 bytes in total, counted by their stated
  sizes; more is `err toobig`.
- Type 10 is a checksum: 4 bytes, the sum of the bytes before it in its row, mod 2^32, most
  significant byte first. A wrong checksum, or one that is not 4 bytes, is `err checksum`.
- Groups may nest up to 4 deep; deeper is `err badtype`.

`./check` builds the program and runs the cases in `cases/`.
