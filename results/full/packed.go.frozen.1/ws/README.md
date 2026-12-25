# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte, one length byte, then the value.

- Length: a byte below 128 is the length. A byte of 128 or more has low 7 bits giving how many
  length bytes follow (1 to 4, most significant first).
- Types: 1 to 7 are plain values (type 7 may be up to 4096 bytes, others up to 1024). 8 is a
  group whose value is a row of fields. 9 is a packed group: its value is the unpacked size,
  then blocks. A block below 128 copies its byte plus 1 bytes; a block of 128 or more repeats
  a byte run of its low 7 bits plus 3, from the distance that follows. Sizes and distances are
  base-128 numbers of at most 4 bytes. All packed groups in one message may unpack to at most
  65536 bytes. 10 is a checksum of exactly 4 bytes: the sum of the bytes before it in its row,
  modulo 2^32, most significant byte first.
- Groups may nest 4 deep.

The reply is `ok`, then ` TYPE:LENGTH:START` for each plain field, where START is the first eight
bytes of the value in hex, or ` TYPE:[FIELDS]` for a group, with its fields separated by spaces.
A bad message gets `err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed`,
`err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
