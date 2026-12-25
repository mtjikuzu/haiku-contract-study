# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is one type byte (1 to 10), one length, then the value.

- **Length.** A length byte below 128 is the length. A byte of 128 or more has its low 7 bits
  set to the number of length bytes that follow (1 to 4, most significant first). Any other
  count is `err toolong`.
- **Limits.** Type 7 (firmware) values may hold up to 4096 bytes; every other type up to 1024.
  More is `err toolong`.
- **Types 1 to 7:** plain values.
- **Type 8, group.** The value is a row of fields, printed as `8:[...]`.
- **Type 9, packed group.** The value starts with the unpacked size (base-128: 7 bits per byte,
  lowest first, top bit set on every byte but the last, at most 4 bytes), then holds blocks
  until the value ends. A block whose first byte is below 128 is plain: that byte plus 1 bytes
  follow and are copied. A block whose first byte is 128 or more is a repeat: its low 7 bits plus
  3 is how many bytes to repeat, and a base-128 distance follows (1 is the last unpacked byte).
  A repeat may run into the bytes it is producing. The unpacked bytes are a row of fields,
  printed as `9:[...]`. Bad packing, or an unpacked size that does not match, is `err packed`.
- **Budget.** All packed groups in one message together may state at most 65536 unpacked bytes.
  More is `err toobig`. The stated size counts even if the blocks are bad.
- **Type 10, checksum.** Exactly 4 bytes: the sum of all bytes that come before this field in the
  same row, most significant byte first. Wrong, or not 4 bytes, is `err checksum`.
- **Nesting.** Groups of either kind may sit inside each other up to 4 deep. Deeper is `err badtype`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex. A group prints as `TYPE:[FIELDS]` with its fields separated by single spaces.

Errors: `err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed`, `err toobig`,
`err checksum`. A message with several faults gets one of the matching errors.

`./check` builds the program and runs the cases in `cases/`.
