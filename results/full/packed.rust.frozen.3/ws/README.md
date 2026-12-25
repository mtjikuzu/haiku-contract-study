# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte, one length, then the value. The length is one byte
(0 to 127), or a byte from 128 to 132 whose low 7 bits give the number of length bytes that follow
(1 to 4, most significant first).

Types:
- 1 to 7: plain fields. Type 7 may hold up to 4096 bytes; the others up to 1024.
- 8: a group. Its value is a row of fields.
- 9: a packed group. Its value is the unpacked size (base-128, at most 4 bytes), then blocks. A
  block starting with a byte below 128 copies that byte plus 1 bytes. A byte of 128 or more starts
  a repeat of its low 7 bits plus 3 bytes, from a distance (base-128, at most 4 bytes; 1 is the last
  byte). All packed groups in one message may unpack to 65536 bytes together.
- 10: a checksum of exactly 4 bytes: the sum of all bytes before it in its row, mod 2^32.

Groups and packed groups may nest up to 4 deep.

The reply is `ok`, then one entry per field. A plain field prints as ` TYPE:LENGTH:START`, where
START is the first eight bytes of the value in hex. A group prints as `8:[...]` and a packed group
as `9:[...]`, with the fields inside separated by single spaces. A bad message gets `err hex`,
`err truncated`, `err toolong`, `err badtype`, `err packed`, `err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
