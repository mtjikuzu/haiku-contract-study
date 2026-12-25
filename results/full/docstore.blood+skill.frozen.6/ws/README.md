# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as that document, creating missing folders and replacing
  an older version. It prints `ok saved`, or `err refused` or `err io`. The path ends at the first
  space; TEXT is everything after that one space. A `put` with no space after the path is `err command`.

A PATH is up to 4 folders and then the document, such as `reports/2026/q3.txt`. `\` works as a
separator too, and one leading `./` is ignored. Each part must be a plain name (see `contract.blood`).
Any other path gets `err refused`, and so does a symlink or a non-folder where a folder should be, or a
symlink or folder where the document should be.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed. Those
tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
