# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte, one length byte, then the value. A length byte below
128 is the length. A length byte of 128 or more says how many length bytes follow (1 to 4, most
significant first); other counts are refused. Types 1 to 7 are values of up to 1024 bytes, except
type 7 (firmware), which may hold up to 4096. Types 8 and 9 are limited to 1024 bytes as well.

- Type 8 is a group: its value is a row of fields, shown as `8:[...]`.
- Type 9 is a packed group, shown as `9:[...]`. Its value starts with the unpacked size, then holds
  blocks. A block that starts with a byte below 128 is plain: that byte plus 1 bytes are copied.
  A byte of 128 or more is a repeat: its low 7 bits plus 3 is the count, and a number follows that
  gives the distance back in the unpacked bytes (1 is the last byte). A repeat may overlap the bytes
  it produces. Sizes and distances are base-128 numbers of at most 4 bytes, lowest 7 bits first.
  The unpacked bytes are a row of fields. All packed groups in one message may unpack to at most
  65536 bytes in total, counted by the sizes they state.
- Type 10 is a checksum: exactly 4 bytes, the sum of all bytes before it in the same row, as a
  big-endian number (modulo 2^32).

Groups nest up to 4 deep. The reply is `ok`, then ` TYPE:LENGTH:START` for each field (or the
`TYPE:[...]` form for groups), where START is the first eight bytes of the value in hex. A bad
message gets `err hex`, `err truncated`, `err toolong`, `err badtype`, `err checksum`,
`err packed` or `err toobig`. When a message has more than one fault, any of the matching errors
may be reported.

`./check` builds the program and runs the cases in `cases/`.
