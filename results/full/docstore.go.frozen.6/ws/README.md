# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document, creating missing folders and
  replacing any older version. It prints `ok saved`, or `err refused` or `err io`.

A PATH is up to 4 folders and then the document, such as `reports/2026/q3.txt`. Each part is a
plain name (letters, digits, `.`, `_`, `-`; 1 to 64 bytes; not starting with a dot). `\` is read as
`/`, and a leading `./` is ignored. Any other path is refused. A missing document is `err missing`
for `get`. A line that is not a known command gets `err command`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed. Those
tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
