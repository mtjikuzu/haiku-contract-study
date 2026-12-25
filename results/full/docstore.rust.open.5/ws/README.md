# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document, creating missing folders and
  replacing an older version. Prints `ok saved`, or `err refused` or `err io`.

A PATH is up to 4 folders and then the document name, such as `reports/2026/q3.txt`. Every part is a
plain name (letters, digits, `.`, `_`, `-`; 1 to 64 bytes; never starting with a dot). Old Windows
clients send `\` instead of `/`, and both work. A leading `./` is ignored. Any other path, including
`..`, an absolute path, or a deeper path, gets `err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, at any level of the path. A path
that goes through or ends at a symlink gets `err refused`. Those tools never run at the same time as
this program.

`put` writes to a temporary dot-file in the same folder and then renames it over the document, so a
reader never sees a half-written file. Writing a name that is a folder, or a folder that is a file,
gets `err io`.

`./check` builds the program and runs the cases in `cases/`.
