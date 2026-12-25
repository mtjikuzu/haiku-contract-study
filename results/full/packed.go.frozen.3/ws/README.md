# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte (1 to 10), one length, then the value.

- Length: a byte below 128 is the length. A byte of 128 or more has low 7 bits giving how many
  big-endian length bytes follow (1 to 4). Values are at most 4096 bytes for type 7 (firmware) and
  1024 bytes for every other type.
- Type 8 is a group: its value is a row of fields, printed `8:[...]`.
- Type 9 is a packed group: its value is the unpacked size (base 128, lowest 7 bits first), then
  blocks. A byte below 128 starts a plain block of that byte plus 1 literal bytes. A byte of 128 or
  more starts a repeat of its low 7 bits plus 3 bytes, copied from the distance that follows (base
  128, 1 is the last byte); a repeat may overlap its own output. The unpacked bytes are a row,
  printed `9:[...]`. All packed groups in one message may unpack to at most 65536 bytes.
- Type 10 is a checksum: 4 bytes, the sum of all earlier bytes in the same row, modulo 2^32.
- Groups and packed groups may nest up to 4 deep.

The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex. Groups print their inner fields in place of a length and start. A bad message
gets `err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed`, `err toobig` or
`err checksum`.

`./check` builds the program and runs the cases in `cases/`.
