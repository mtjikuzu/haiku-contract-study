# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as that document, creating missing folders and
  replacing an older version. It prints `ok saved`, or `err refused` or `err io`. TEXT is the rest of
  the line after the first space, so it may contain spaces. A line with no TEXT gets `err command`.

A PATH is up to 4 folders and then the document name, such as `reports/2026/q3.txt`. `\` works as
a separator too, and one leading `./` is allowed. Every part must be a plain name (see
`is_plain_name` in `contract.blood`), so `..`, empty parts and absolute paths are refused.

Paths come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, and a path that goes through one, or
that would replace one, is refused. Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
