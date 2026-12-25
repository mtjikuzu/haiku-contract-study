# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as that document, creating missing folders and
  replacing an older version. It prints `ok saved`, or `err refused` or `err io`. The path ends at
  the first space; the rest of the line is TEXT.

A PATH is up to 4 folders and then the document, such as `reports/2026/q3.txt`. Each name is a plain
name (letters, digits, `.`, `_`, `-`; 1 to 64 bytes; never starting with a dot). `\` is accepted as
a separator, and a leading `./` is ignored. Anything else in a path gets `err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, in folders or in the document
itself, and a path that goes through one gets `err refused`. Those tools never run at the same time
as this program.

`./check` builds the program and runs the cases in `cases/`.
