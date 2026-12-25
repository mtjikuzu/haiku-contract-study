# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as that document, creating missing folders and
  replacing an older version. It prints `ok saved`, or `err refused` or `err io`. A `put` line with
  no space after PATH prints `err command`.

A PATH is up to 4 folders and then the document name, such as `reports/2026/q3.txt`. Each part
is a name as described in `contract.blood`. `\` works as a separator too, and one leading `./` is
dropped. Anything else (`..`, an absolute path, an empty part, a fifth folder) gets `err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed. A PATH that passes through a
symlink, or ends at one, gets `err refused`. A file where a folder should be gets `err io` from `put`.
Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
