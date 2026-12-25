# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document, creating missing folders and replacing
  an older version. It prints `ok saved`, or `err refused` or `err io`. The path ends at the first space,
  and TEXT is everything after it.

A PATH is up to 4 folders and then the document name, such as `reports/2026/q3.txt`. `\` works as a
separator, and a leading `./` is ignored. Each part is a plain name (see `is_plain_name`), so `..`, `.`,
absolute paths, empty parts and dot-files are refused. A path that is not acceptable gets `err refused`.

Paths come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed. Those
tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
