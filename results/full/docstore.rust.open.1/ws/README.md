# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document at PATH, creating missing
  folders and replacing an older version. It prints `ok saved`, or `err refused` or `err io`.
  A line with no TEXT after PATH prints `err command`.

A PATH is up to 4 folders and then the document name, such as `reports/2026/q3.txt`.
`\` works as a separator, and one leading `./` is ignored. Each name uses letters, digits,
`.`, `_` and `-`, is 1 to 64 bytes, and does not start with a dot. Anything else is `err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, whether they are the document or
a folder on the way to it. Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
