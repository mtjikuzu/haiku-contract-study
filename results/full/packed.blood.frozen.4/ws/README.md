# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is one type byte (1 to 10), a length, then the value.

- **Length.** A length byte below 128 is the length. A byte of 128 or more says how many length
  bytes follow in its low 7 bits (1 to 4, most significant byte first). Any other count is `err toolong`.
- **Limits.** Type 7 (firmware) may hold up to 4096 bytes. Every other type may hold up to 1024.
- **Type 8, group.** The value is a row of fields, printed as `8:[...]`.
- **Type 9, packed group.** The value starts with the unpacked size, a base-128 number of 1 to 4
  bytes, lowest 7 bits first, with the top bit set on every byte but the last. Then come blocks
  until the value ends:
  - A block whose first byte is below 128 is plain: that byte plus 1 bytes follow, copied as they are.
  - A block whose first byte is 128 or more is a repeat: its low 7 bits plus 3 is how many bytes to
    repeat, and a base-128 distance follows (1 is the last unpacked byte). A repeat may overlap the
    bytes it produces.

  The unpacked bytes are a row of fields, printed as `9:[...]`. Bad packing, or a size that does not
  match the unpacked length, is `err packed`.
- **Type 10, checksum.** Exactly 4 bytes: the sum of all bytes before this field in the same row,
  modulo 2^32, most significant byte first. It is printed like any other field. A wrong checksum, or a
  length other than 4, is `err checksum`.
- **Nesting.** Groups of either kind may nest up to 4 deep. Deeper is `err badtype`.
- **Packed budget.** All packed groups in one message together may unpack to at most 65536 bytes,
  counted by the size each one states. More is `err toobig`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex. A group prints as `TYPE:[fields]` with its fields separated by single spaces.
A bad message gets `err hex`, `err truncated`, `err toolong`, `err badtype`, `err checksum`,
`err packed` or `err toobig`. When several faults are present, one of the matching errors is returned.

`./check` builds the program and runs the cases in `cases/`.
