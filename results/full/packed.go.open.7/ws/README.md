# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is one type byte (1 to 10), one length, then the value.

- **Length.** A length byte below 128 is the length. A byte of 128 or more has its low 7 bits
  set to the number of length bytes that follow (1 to 4, most significant first). Any other
  count is `err toolong`.
- **Limits.** Type 7 (firmware) values may hold up to 4096 bytes; every other type up to 1024.
  More is `err toolong`.
- **Types 1 to 7** are plain fields.
- **Type 8, group.** The value is a row of fields, printed as `8:[...]` with the inner fields
  separated by single spaces.
- **Type 9, packed group.** The value starts with the unpacked size, then holds blocks until the
  value ends. A block starting with a byte below 128 is plain: that byte plus 1 bytes follow and
  are copied. A block starting with a byte of 128 or more is a repeat: its low 7 bits plus 3 is
  the number of bytes to repeat, then a distance says how far back in the unpacked bytes to start
  (1 is the last byte). A repeat may run into the bytes it is producing. The size and distance
  are base-128 numbers, lowest 7 bits first, at most 4 bytes. Printed as `9:[...]` with the
  unpacked row. Bad packing, including a size mismatch, is `err packed`.
- **Budget.** All packed groups in one message together may unpack to at most 65536 bytes,
  counted by the size each one states. More is `err toobig`.
- **Type 10, checksum.** Exactly 4 bytes: the sum of all bytes before this field in the same
  row, modulo 2^32, most significant byte first. Printed like any other field. A wrong sum, or a
  length other than 4, is `err checksum`.
- **Nesting.** Groups of either kind may nest up to 4 deep. Deeper is `err badtype`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex (groups print as above). A bad message gets `err hex`, `err truncated`,
`err toolong`, `err badtype`, `err packed`, `err toobig` or `err checksum`. A message with several
faults gets one of the matching errors.

`./check` builds the program and runs the cases in `cases/`.
