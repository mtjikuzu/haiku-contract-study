# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document at PATH, creating missing
  folders and replacing an older version. It prints `ok saved`, or `err refused` or `err io`.

A PATH is up to 4 folders and then the document, such as `reports/2026/q3.txt`. Each part is a
plain name (see `IsPlainName`). `\` works as a separator, and one leading `./` is ignored. Anything
else, such as `..`, an empty part, or a leading `/`, gets `err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, so a symlink in the path or as the
document gets `err refused`. Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
