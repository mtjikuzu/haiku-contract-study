# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as that document, creating missing folders and
  replacing an older version. It prints `ok saved`, or `err refused` or `err io`. A missing TEXT
  (no space after PATH) gets `err command`.

A PATH is up to 4 folders and then the document name, such as `reports/2026/q3.txt`. `\` counts as `/`,
and one leading `./` is ignored. Each part is a plain name (letters, digits, `.`, `_`, `-`; 1 to 64 bytes;
not starting with a dot). Anything else, including `..`, an absolute path, or an empty part, gets `err refused`.
A line ending in CR (CRLF) has the CR removed first.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, at any level of the path. A symlink
on the path gets `err refused`. Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
