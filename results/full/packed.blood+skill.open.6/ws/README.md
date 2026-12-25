# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is one type byte (1 to 10), one length, then the value.
The length is one byte, 0 to 127, or a long form: a byte of 128 or more whose low 7 bits give
the number of length bytes that follow (1 to 4, most significant first). Other counts are
`err toolong`. Types 1 to 6 and 8 to 10 hold up to 1024 bytes; type 7 (firmware) holds up to 4096.

- Type 8 is a group. Its value is itself a row, printed as `8:[...]` with the inner fields
  separated by single spaces.
- Type 9 is a packed group, printed as `9:[...]`. Its value starts with the unpacked size, a
  base-128 number (7 bits per byte, lowest first, top bit set on every byte but the last, at most
  4 bytes). Then come blocks until the value ends. A block whose first byte is below 128 copies
  that byte plus 1 bytes as they are. A block whose first byte is 128 or more repeats: its low 7
  bits plus 3 is the count, and a base-128 number follows giving the distance back in the unpacked
  bytes (1 is the last byte). A repeat may overlap the bytes it produces. The unpacked bytes must
  be exactly the stated size and form a row. Anything wrong with the packing is `err packed`.
- All packed groups in one message together may state at most 65536 unpacked bytes, else
  `err toobig`.
- Type 10 is a checksum: exactly 4 bytes, the sum of all bytes before it in the same row, modulo
  2^32, most significant byte first. It prints like any other field. Otherwise `err checksum`.

Groups may nest up to 4 deep; deeper is `err badtype`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex. A bad message gets `err hex`, `err truncated`, `err toolong`, `err badtype`,
`err packed`, `err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
