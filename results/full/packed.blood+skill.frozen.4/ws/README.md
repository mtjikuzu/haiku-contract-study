# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte (1 to 10), a length, then the value.

- Length: a byte below 128 is the length. A byte of 128 or more has its low 7 bits as a count (1 to 4)
  of length bytes that follow, most significant first. Any other count is `err toolong`.
- Types 1 to 7 are plain fields. Type 7 may be up to 4096 bytes, every other type up to 1024.
- Type 8 is a group: its value is a row of fields.
- Type 9 is a packed group. Its value is the unpacked size (base 128, lowest 7-bit group first,
  at most 4 bytes), then blocks until the value ends. A block starting with a byte below 128 copies
  that byte plus 1 bytes. A block starting with a byte of 128 or more repeats `(byte & 127) + 3` bytes
  from `d` bytes back (`d` is a base-128 number, 1 is the last byte; a repeat may overlap what it
  produces). The unpacked bytes are a row of fields. Bad packing, or unpacked bytes that do not match
  the stated size, is `err packed`.
- All packed groups in one message together may unpack to at most 65536 bytes, counted by the size
  each one states: more is `err toobig`.
- Type 10 is a checksum: 4 bytes, the sum of all bytes before it in the same row, mod 2^32, most
  significant byte first. A wrong sum, or a length other than 4, is `err checksum`.
- Groups and packed groups may nest up to 4 deep. Deeper is `err badtype`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each plain field, where START is the first eight
bytes of the value in hex. A group prints as `TYPE:[...]` with its fields separated by single
spaces, and a packed group prints the same way. A bad message gets `err hex`, `err truncated`,
`err toolong`, `err badtype`, `err packed`, `err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
