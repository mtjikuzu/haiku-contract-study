# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is a type byte (1 to 10), a length, then the value.
A length byte under 128 is the length itself. A byte of 128 or more says how many length bytes
follow (1 to 4, most significant first), so `82 01 2c` is a 300-byte value. Any other count is
`err toolong`. Type 7 (firmware) may hold up to 4096 bytes; every other type up to 1024.

Types: 1 to 7 are plain fields. Type 8 is a group: its value is a row of fields, printed
`8:[...]`. Type 9 is a packed group, printed `9:[...]`: its value is the unpacked size (base-128,
at most 4 bytes), then blocks. A block starting below 128 is plain: that byte plus 1 bytes are
copied. A block starting at 128 or more is a repeat: its low 7 bits plus 3 bytes are copied from
`distance` bytes back (base-128, 1 is the last byte), and may overlap the bytes it produces. The
unpacked bytes must be a row of fields. Type 10 is a checksum of exactly 4 bytes: the sum of every
byte before it in its row, mod 2^32, most significant byte first.

Groups nest up to 4 deep. All packed groups in one message may unpack to 65536 bytes in total,
counted from the sizes they state.

The reply is `ok`, then ` TYPE:LENGTH:START` for each plain field, where START is the first eight
bytes of the value in hex. Groups print their fields in place. A bad message gets `err hex`,
`err truncated`, `err toolong`, `err badtype`, `err packed`, `err toobig` or `err checksum`. A
message with several faults gets one of the matching errors.

`./check` builds the program and runs the cases in `cases/`.
