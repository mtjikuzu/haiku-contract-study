# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields. Each field is one type byte (1 to 10), one length, then the value.
A length byte below 128 is the length itself. A length byte of 128 or more says how many bytes of
length follow (1 to 4, most significant first); any other count is `err toolong`.

Types:

- 1 to 6: plain bytes. Type 7 is firmware and may hold up to 4096 bytes; every other type up to 1024.
- 8: a group. The value is itself a row of fields, printed as `8:[...]`.
- 9: a packed group, printed as `9:[...]`. The value starts with the unpacked size (base-128, at most
  4 bytes), then blocks until the value ends. A block whose first byte is below 128 copies that byte
  plus 1 literal bytes. A block whose first byte is 128 or more repeats the last `distance` unpacked
  bytes: the low 7 bits plus 3 is the count, and a base-128 distance follows (1 is the last byte; the
  copy may overlap what it produces). The unpacked bytes are a row of fields. All packed groups in one
  message together may unpack to at most 65536 bytes, counted by their stated sizes.
- 10: a checksum of exactly 4 bytes: the sum of the bytes before it in the same row, big-endian.

Groups may nest up to 4 deep; deeper is `err badtype`.

The reply is `ok`, then ` TYPE:LENGTH:START` for each plain field, where START is the first eight
bytes of the value in hex. Groups print their inner fields in place of a value.

Errors: `err hex`, `err truncated`, `err toolong`, `err badtype`, `err packed` (bad packing, including
a size that does not match), `err toobig` (packed groups unpack to more than 65536 bytes in total) and
`err checksum` (wrong sum, or a checksum field that is not 4 bytes).

`./check` builds the program and runs the cases in `cases/`.
