# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves `TEXT` and a newline as the document, creating missing folders and
  replacing an older version. It prints `ok saved`, or `err refused` or `err io`. `TEXT` is
  everything after the first space following the path.

A PATH is up to 4 folders and then the document, such as `reports/2026/q3.txt`. A `\` is read as
`/`, and a leading `./` is dropped, so `.\reports\2026\q3.txt` works too. Each name must be 1 to 64
bytes of letters, digits, `.`, `_` or `-`, and must not start with a dot. Any other PATH gets
`err refused`.

Paths come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed. A symlink anywhere in the PATH, or
at the document itself, gets `err refused`. Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
