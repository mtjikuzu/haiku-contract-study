# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is one type byte (1 to 10), one length byte, then the value.

- Length byte below 128: that is the length.
- Length byte 128 or more: its low 7 bits say how many bytes of length follow (1 to 4, most
  significant byte first). Any other count is `err toolong`.
- Maximum value length: 4096 for type 7 (firmware), 1024 for types 1 to 6 and 8 to 9, and exactly
  4 for type 10.

Types:

- 1 to 7: ordinary fields.
- 8: a group. Its value is itself a row of fields, printed as `8:[...]`.
- 9: a packed group, printed as `9:[...]`. Its value starts with the unpacked size as a base-128
  number, then blocks until the value ends. A block whose first byte is below 128 is plain: that
  byte plus 1 bytes follow and are copied. A block whose first byte is 128 or more is a repeat: its
  low 7 bits plus 3 is how many bytes to repeat, and a base-128 number follows giving how far back
  in the unpacked bytes to start (1 is the last byte). A repeat may overlap the bytes it produces.
  Base-128 numbers have 7 bits per byte, lowest first, the top bit set on every byte but the last,
  and at most 4 bytes. The unpacked bytes are a row of fields.
- 10: a checksum of exactly 4 bytes: the sum of all bytes before this field in the same row (modulo
  2^32), most significant byte first.

Groups of either kind may nest up to 4 deep. All packed groups in one message together may unpack
to at most 65536 bytes, counted by the sizes they state.

The reply is `ok`, then ` TYPE:LENGTH:START` for each ordinary or checksum field, where START is the
first eight bytes of the value in hex. Groups print their inner fields in brackets, separated by
single spaces. A bad message gets one error: `err hex`, `err truncated`, `err toolong`,
`err badtype`, `err checksum`, `err packed` or `err toobig`. A message with several faults gets one
of the matching errors.

`./check` builds the program and runs the cases in `cases/`.
