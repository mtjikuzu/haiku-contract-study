# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte (1 to 10), a length, then the value.

- **Length.** A length byte below 128 is the length. A byte of 128 or more says, in its low 7 bits,
  how many length bytes follow (1 to 4, most significant first). Any other count is `err toolong`.
  A firmware field (type 7) may be up to 4096 bytes; every other type up to 1024.
- **Plain fields** (types 1 to 7) print as `TYPE:LENGTH:START`, where START is the first eight bytes
  of the value in hex.
- **Group** (type 8). Its value is a row of fields, printed as `8:[...]` with the inner fields
  separated by single spaces.
- **Packed group** (type 9), printed as `9:[...]`. The value starts with the unpacked size, then holds
  blocks until the value ends. A block whose first byte is below 128 is plain: that byte plus 1 bytes
  follow and are copied. A block whose first byte is 128 or more is a repeat: its low 7 bits plus 3 is
  the number of bytes to repeat, and a number follows giving how far back to start (1 is the last
  byte). A repeat may run into the bytes it is producing. The size and the distance are base-128
  numbers (7 bits per byte, lowest first, top bit set on every byte but the last, at most 4 bytes).
  The unpacked bytes are a row of fields. Bad packing, or a size that does not match, is `err packed`.
  All packed groups in one message together may unpack to at most 65536 bytes, counted by the sizes
  they state; more is `err toobig`.
- **Checksum** (type 10). Exactly 4 bytes: the sum of all bytes before this field in the same row,
  modulo 2^32, most significant byte first. It prints like any other field. A wrong sum, or a length
  other than 4, is `err checksum`.
- Groups may nest up to 4 deep. Deeper is `err badtype`.

The reply is `ok`, then ` FIELD` for each top-level field. A bad message gets one of `err hex`,
`err truncated`, `err toolong`, `err badtype`, `err packed`, `err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
