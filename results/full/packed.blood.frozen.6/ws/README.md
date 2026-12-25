# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is a type byte, a length, then the value. The type is 1 to 10:

- Types 1 to 7 are plain values. Type 7 is a firmware field and may be longer.
- Type 8 is a group. Its value is a row of fields, printed as `8:[...]`.
- Type 9 is a packed group. Its value is a row of fields packed as described below, printed as `9:[...]`.
- Type 10 is a checksum: exactly 4 bytes, the sum of all bytes before it in the same row, most significant byte first.

A length byte below 128 is the length. A length byte of 128 or more has a low 7 bits that say how many
big-endian length bytes follow (1 to 4). Other counts are `err toolong`. Type 7 values may be up to 4096
bytes, and every other type up to 1024.

Packed value: a base-128 size (the unpacked byte count), then blocks until the value ends. A block whose
first byte is below 128 copies that byte plus 1 bytes as they are. A block whose first byte is 128 or more
repeats earlier unpacked bytes: its low 7 bits plus 3 is the count, followed by a base-128 distance, where
1 is the last byte. A repeat may overlap the bytes it produces. Numbers are base-128, lowest group first,
with at most 4 bytes. All packed groups in one message may unpack to at most 65536 bytes in total,
counted by each group's stated size.

Groups of either kind may nest up to 4 deep. Deeper is `err badtype`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each plain field, where START is the first eight bytes
of the value in hex, and ` 8:[...]` or ` 9:[...]` for groups. A bad message gets one of `err hex`,
`err truncated`, `err toolong`, `err badtype`, `err packed`, `err toobig` or `err checksum`.

`./check` builds the program and runs the cases in `cases/`.
