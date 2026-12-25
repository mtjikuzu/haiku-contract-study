# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document at PATH, creating missing folders and
  replacing an older version. It prints `ok saved`, or `err refused` or `err io`.

A PATH is up to 4 folders and then the document, such as `reports/2026/q3.txt`. `\` works as `/`,
and one leading `./` is dropped. Each part is a name of letters, digits, `.`, `_` and `-`, up to
64 bytes, never starting with a dot. Any other path is `err refused`. Folders on the way must be
real folders: a symbolic link on the path is refused, and never followed.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed. Those
tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
