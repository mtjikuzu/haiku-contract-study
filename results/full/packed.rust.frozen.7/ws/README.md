# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte, one length, then the value.

- Length: a byte below 128 is the length. A byte of 128 or more has its low 7 bits as a count
  (1 to 4) of length bytes that follow, most significant first. Any other count is `err toolong`.
  Type 7 may hold up to 4096 bytes; every other type up to 1024.
- Types 1 to 7 are plain fields. The reply shows `TYPE:LENGTH:START`, where START is the first
  eight bytes of the value in hex.
- Type 8 is a group: its value is a row of fields, shown as `8:[...]` with the inner fields
  separated by single spaces.
- Type 9 is a packed group, shown as `9:[...]`. Its value is the unpacked size (base-128), then
  blocks up to the end of the value. A byte below 128 starts a plain block: that byte plus 1
  bytes, copied. A byte of 128 or more starts a repeat: its low 7 bits plus 3 is the number of
  bytes to copy, and a base-128 distance follows (1 is the last unpacked byte). A repeat may
  overlap the bytes it produces. The unpacked size must match exactly, else `err packed`.
  All packed groups in one message together may unpack to at most 65536 bytes, else `err toobig`.
  The stated size counts even when the blocks are bad.
- Type 10 is a checksum: exactly 4 bytes, the sum of all bytes before it in its row, mod 2^32,
  most significant byte first. Otherwise `err checksum`.
- Groups may nest 4 deep. Deeper is `err badtype`.

The reply is `ok`, then one entry per field. A bad message gets `err hex`, `err truncated`,
`err toolong`, `err badtype`, `err packed`, `err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
