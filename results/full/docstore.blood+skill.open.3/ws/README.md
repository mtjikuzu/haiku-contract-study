# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as that document, creating missing folders and
  replacing an older version. It prints `ok saved`, or `err refused` or `err io`. The path ends at the
  first space; TEXT is the rest of the line. A line with no TEXT is `err command`.

A PATH is up to 4 folders and then the document name, such as `reports/2026/q3.txt`. A `\` counts as
`/` (old Windows clients), and one leading `./` is dropped. Each part must be a plain name (see
`contract.blood`). Anything else, including `..`, an empty part, or a fifth folder, is `err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, at any step of a path. A `put` onto
a symlink, a folder, or any other non-file is `err refused`. Those
tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
