# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document at PATH, creating missing folders
  and replacing an older version. It prints `ok saved`, or `err refused` or `err io`.

A PATH is up to 4 folders and then the document name, such as `reports/2026/q3.txt`. A `\` works as
a separator, and a leading `./` is ignored. Each part is a plain name (see `contract.rs`), so `..`,
empty parts and absolute paths are refused. A PATH that is not acceptable gets `err refused`.
`put` takes the path up to the first space; TEXT is everything after it. A line with no TEXT is
`err command`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, neither as a folder on the path nor
as the document itself, and a `put` through one is refused. Those
tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
