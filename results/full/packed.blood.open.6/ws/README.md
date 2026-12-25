# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is one type byte (1 to 10), one length, then the value.

- A length byte of 0 to 127 is the length itself.
- A length byte of 128 or more says, in its low 7 bits, how many length bytes follow (1 to 4, most
  significant first). Any other count is `err toolong`.
- Type 7 (firmware) values may be up to 4096 bytes. Every other type may be up to 1024.

Types:

- 1 to 7 are plain fields.
- 8 is a group. Its value is a row of fields, printed as `8:[...]`.
- 9 is a packed group, printed as `9:[...]`. Its value starts with the unpacked size, a base-128
  number, then blocks until the value ends. A block whose first byte is below 128 is plain: that byte
  plus 1 bytes follow and are copied. A block whose first byte is 128 or more is a repeat: its low
  7 bits plus 3 is how many bytes to repeat, and a base-128 distance follows (1 is the last byte
  produced). A repeat may overlap the bytes it is producing. The unpacked bytes are a row of fields.
  A base-128 number is 7 bits per byte, lowest first, the top bit set on every byte but the last,
  and at most 4 bytes.
- 10 is a checksum: exactly 4 bytes, the sum of all bytes before it in the same row, most significant
  byte first.

Groups may sit inside each other up to 4 deep.

The reply is `ok`, then ` TYPE:LENGTH:START` for each plain field, where START is the first eight
bytes of the value in hex. Groups print as above, with their fields separated by single spaces.

Errors:

- `err hex`: the line is not hex.
- `err truncated`: a field runs past the end of its row.
- `err toolong`: a length is bad or over the limit for its type.
- `err badtype`: a type is not 1 to 10, or groups are nested deeper than 4.
- `err packed`: the packing is wrong, including a size that does not match.
- `err toobig`: the packed groups of one message declare more than 65536 unpacked bytes in total.
  This counts the declared size of each packed group, even if its blocks are bad.
- `err checksum`: a checksum is wrong or is not 4 bytes.

A message with several faults gets one of the matching errors.

`./check` builds the program and runs the cases in `cases/`.
