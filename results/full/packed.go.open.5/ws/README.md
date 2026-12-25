# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is one type byte (1 to 10), a length, then the value.

- **Length**: a byte below 128 is the length. A byte of 128 or more says how many bytes of length
  follow (1 to 4, most significant first); its low 7 bits are that count. Any other count is `err toolong`.
- **Limits**: type 7 (firmware) values may be up to 4096 bytes; every other type up to 1024.
- **Type 8, group**: the value is itself a row of fields.
- **Type 9, packed group**: the value starts with the unpacked size, then blocks until the value
  ends. A block whose first byte is below 128 is plain: that byte plus 1 bytes are copied. A block
  whose first byte is 128 or more is a repeat: its low 7 bits plus 3 is the number of bytes to
  repeat, followed by the distance back into the unpacked bytes (1 is the last byte). A repeat may
  overlap the bytes it makes. Sizes and distances are base-128 numbers, lowest 7 bits first, at most
  4 bytes. The unpacked bytes are a row of fields.
- **Type 10, checksum**: exactly 4 bytes holding the sum of all bytes before it in its row, most
  significant first.
- Groups of either kind may nest up to 4 deep.
- All packed groups in one message together may unpack to at most 65536 bytes.

The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex. A group prints as `TYPE:[fields]`, with its inner fields separated by single
spaces. A bad message gets `err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed`,
`err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
