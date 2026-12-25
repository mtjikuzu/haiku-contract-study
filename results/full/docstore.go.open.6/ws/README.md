# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as that document, creating missing folders and
  replacing an older version. It prints `ok saved`, or `err refused` or `err io`. A `put` line with
  no TEXT part (no space after PATH) prints `err command`.

A PATH is up to 4 folders and then the document, such as `reports/2026/q3.txt`. Backslashes count as
`/` (old Windows clients), and one leading `./` is dropped. Each part must be a plain name: letters,
digits, `.`, `_`, `-`, 1 to 64 bytes, not starting with a dot. So `.`, `..` and empty parts are refused.
Any other PATH gets `err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, so a symlink anywhere on the PATH
(a folder or the document itself) gets `err refused`. A `put` also refuses a folder at the PATH.
Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`. `cases/store` holds the fixtures,
including symlinks (`link.txt`, `linkdir`, `escape`) that must never be followed.
