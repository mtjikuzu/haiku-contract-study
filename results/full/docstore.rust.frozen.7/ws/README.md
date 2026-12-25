# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as that document, creating missing folders and
  replacing an older version. It prints `ok saved`, or `err refused` or `err io`.

A PATH is `[folder/]...name`: at most 4 folders, then the document, e.g. `reports/2026/q3.txt`.
`\` works as a separator, and a leading `./` is allowed. Every folder and the name must be a plain
name (letters, digits, `.`, `_`, `-`; 1 to 64 bytes; not starting with a dot). Anything else gets
`err refused`. A `put` writes to a temporary file in the same folder and renames it over the
document.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, so a symlink anywhere on a path
gets `err refused`. Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
