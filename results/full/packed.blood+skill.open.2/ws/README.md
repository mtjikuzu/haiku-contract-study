# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is a type byte (1 to 10), a length, then the value.

- Length: a byte below 128 is the length. A byte of 128 or more means its low 7 bits give a count
  (1 to 4) of big-endian length bytes that follow. Any other count is `err toolong`. Type 7 values
  may be up to 4096 bytes; every other type up to 1024.
- Type 8 is a group. Its value is a row of fields, printed as `8:[...]`.
- Type 9 is a packed group, printed as `9:[...]`. Its value is the unpacked size (a base-128 number),
  then blocks. A block starting below 128 is a literal of that byte plus 1 bytes. A block starting at
  128 or more repeats `(low 7 bits) + 3` bytes from `distance` bytes back (a base-128 number, 1 is the
  last byte); the repeat may overlap the bytes it produces. The unpacked bytes must be exactly the
  stated size, and they form a row of fields.
- Type 10 is a checksum: 4 bytes, the sum of the bytes before it in the same row, modulo 2^32, most
  significant byte first.
- Groups may nest up to 4 deep. All packed groups in one message may unpack to at most 65536 bytes,
  counted by the size each one states.

The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex (groups and packed groups show their inner fields instead). A bad message gets
`err hex`, `err truncated`, `err toolong`, `err badtype`, `err checksum`, `err packed` or
`err toobig`. A message with several faults gets one of the matching errors.

`./check` builds the program and runs the cases in `cases/`.
