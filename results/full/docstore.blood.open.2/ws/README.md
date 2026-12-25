# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as that document, creating missing folders and
  replacing an older version. It prints `ok saved`, or `err refused` or `err io`. TEXT is everything
  after the first space following PATH. A `put` with no space after PATH prints `err command`.

A PATH is up to 4 folders and then the document, such as `reports/2026/q3.txt`. Each name between
separators must be a plain name (see `is_plain_name` in `contract.blood`). `/` and `\` both separate
names, and one leading `./` or `.\` is allowed. Anything else, such as `..`, an empty name or a
leading `/`, gets `err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, whether a symlink is a folder on the
path or the document itself. A `get` through a folder that does not exist gets `err missing`. A
`get` or `put` through a folder name that is a symlink or a file gets `err refused`. `put` also
refuses a document path that is a symlink or a folder. Those tools never run at the same time as
this program.

`./check` builds the program and runs the cases in `cases/`.
