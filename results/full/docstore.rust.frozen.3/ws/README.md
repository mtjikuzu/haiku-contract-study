# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as that document, creating missing folders and
  replacing an older version. Prints `ok saved`, or `err refused` or `err io`.

A PATH is up to 4 folders and then the document name, such as `reports/2026/q3.txt`. `\` works as
a separator, and a leading `./` is ignored. `put` ends PATH at the first space, so TEXT may contain spaces.
Any other bad PATH gets `err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, in any folder or as the document
itself. Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
