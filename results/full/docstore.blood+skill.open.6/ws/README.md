# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as that document, creating missing folders and
  replacing an older version. It prints `ok saved`, or `err refused` or `err io`.

A PATH is up to 4 folders and then the document, such as `reports/2026/q3.txt`. `\` works as a
separator, and one leading `./` is dropped. Each folder and document name is 1 to 64 letters,
digits, `.`, `_` or `-`, and may not start with a dot. Anything else is `err refused`.

Paths come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, and a path that goes through one
or ends at one is `err refused`. Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
