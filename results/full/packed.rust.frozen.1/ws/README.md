# Message parser

Reads one hex message per line from stdin and prints one reply per message. Messages come from
devices we do not control, and the parser runs in a small amount of memory.

A message is a row of fields: one type byte (1 to 7), one length byte (0 to 127), then the value.
The reply is `ok`, then ` TYPE:LENGTH:START` for each field, where START is the first eight bytes
of the value in hex. A bad message gets `err hex`, `err truncated`, `err toolong` or `err badtype`.

`./check` builds the program and runs the cases in `cases/`.
