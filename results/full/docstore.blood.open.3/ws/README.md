# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as that document, creating missing folders and
  replacing an older version. It prints `ok saved`, or `err refused` or `err io`. A line with no
  TEXT after the path (`put PATH`) prints `err command`.

A PATH is up to 4 folder names and then the document name, joined by `/`, such as
`reports/2026/q3.txt`. A client may send `\` instead of `/`, and may start the path with `./`.
Each name is a plain name (see `contract.blood`). Anything else is refused.

Paths come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, so a path that goes through one
(or ends at one) gets `err refused`. Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
