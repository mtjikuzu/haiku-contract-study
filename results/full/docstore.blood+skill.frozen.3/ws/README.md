# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as that document, creating missing folders and
  replacing an older version. It prints `ok saved`, or `err refused` or `err io`. A `put` with no
  TEXT (no space after the path) prints `err command`.

A PATH is up to 4 folders and then the document name, such as `reports/2026/q3.txt`. Each part
must be a plain name (see `is_plain_name` in `contract.blood`). A `\` is read as `/`, and one
leading `./` is ignored. Anything else that is not acceptable, such as `..`, an absolute path or a
fifth folder, gets `err refused`. A folder position that holds a file or a symlink is refused too.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, in a folder or as the document.
Those tools never run at the same time as this program.

The folder walk and `put` are in `store.blood`.

`./check` builds the program and runs the cases in `cases/`.
