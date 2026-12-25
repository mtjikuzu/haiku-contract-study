# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document at PATH, creating missing
  folders and replacing an older version. It prints `ok saved`, or `err refused` or `err io`.

A PATH is up to 4 folders and then the document name, such as `reports/2026/q3.txt`. `\` works as
a separator too, and one leading `./` is allowed. Every part must be a plain name (see
`IsPlainName`), so absolute paths, `..`, and empty parts are refused. Lines may end in CRLF.

Paths come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, in any folder of a path or as the
document itself. `put` writes to a temporary file in the same folder and renames it into place.
Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
