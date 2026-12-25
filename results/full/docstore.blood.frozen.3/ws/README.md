# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, creating missing folders and replacing
  an older version. It prints `ok saved`, or `err refused` or `err io`. A `put` with no space after
  the path prints `err command`.

A PATH is up to 4 folders and then the document, such as `reports/2026/q3.txt`. Old Windows
clients send `\` instead of `/`, and some clients put `./` in front; both work. Every name must
be plain (see `contract.blood`). Anything else, including `..`, an empty name, or a path with more
than 4 folders, gets `err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, and a `get` or `put` through one,
or onto one, gets `err refused`. Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
