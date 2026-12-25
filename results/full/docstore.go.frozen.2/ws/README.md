# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document at PATH, creating missing
  folders and replacing an older version. It prints `ok saved`, or `err refused` or `err io`.
  A `put` with no TEXT after the path prints `err command`.

A PATH is up to 4 folders and then the document name, such as `reports/2026/q3.txt`.
Each part is letters, digits, `.`, `_` or `-`, 1 to 64 bytes, and does not start with a dot.
A `\` is read as `/`, and one leading `./` is dropped. Anything else (such as `..`, an
absolute path, or an empty part) gets `err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed (a symlink in the path, or as the
document, gets `err refused`). Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
