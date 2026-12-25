# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document at PATH, creating missing
  folders and replacing an older version. It prints `ok saved`, or `err refused` or `err io`.

A PATH is up to 4 folders followed by the document name, such as `reports/2026/q3.txt`.
Parts are separated by `/` or `\`, and one leading `./` is ignored. Each part is a plain name
(letters, digits, `.`, `_`, `-`; 1 to 64 bytes; not starting with a dot). Anything else gets
`err refused`, including `..`, empty parts and a trailing separator.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, and a path that goes through one
gets `err refused`. Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
