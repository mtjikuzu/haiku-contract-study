# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves `TEXT` followed by a newline as that document, creating missing folders and
  replacing an older version. It prints `ok saved`, or `err refused` or `err io`. Text is everything
  after the first space, so an empty `TEXT` saves an empty line. A line with no space after the path
  (`put PATH`) prints `err command`.

A PATH is up to 4 folders and then the document name, such as `reports/2026/q3.txt`. Folders and
names are each plain names (letters, digits, `.`, `_`, `-`; 1 to 64 bytes; not starting with `.`).
`\` counts as `/`, and one leading `./` is allowed. Anything else in a path, including `..`, an empty
part (`a//b`, a trailing `/`), or a fifth folder, is `err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed. A symlink anywhere in a path, or as
the document itself, is `err refused`. A folder that is missing (or is a file) on a `get` is
`err missing`; `put` creates it, but refuses a file in the way. Those
tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
