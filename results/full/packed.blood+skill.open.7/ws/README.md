# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte, one length, then the value.

- Length: a byte below 128 is the length. A byte of 128 or more says how many length bytes follow
  (1 to 4, most significant first); any other count is `err toolong`.
- Types 1 to 7 are plain fields. Type 7 (firmware) may take up to 4096 bytes, every other type 1024.
- Type 8 is a group: its value is a row of fields.
- Type 9 is a packed group: its value is the unpacked size (base 128), then blocks. A block that
  starts with a byte below 128 copies that byte plus 1 bytes. A block that starts with a byte of
  128 or more repeats the last bytes: its low 7 bits plus 3 is the count, then a base-128 distance
  (1 is the last byte) follows. Packing that is wrong or does not match the size is `err packed`.
  All packed groups in one message may unpack to 65536 bytes in total; more is `err toobig`.
- Type 10 is a checksum: 4 bytes, the sum of the bytes before it in its row, most significant byte
  first. A wrong checksum, or one that is not 4 bytes, is `err checksum`.
- Groups may nest 4 deep; deeper is `err badtype`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex. A group prints as `TYPE:[...]`, with its fields inside. A bad message gets
`err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed`, `err toobig` or
`err checksum`.

`./check` builds the program and runs the cases in `cases/`.
