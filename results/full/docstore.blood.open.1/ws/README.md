# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document at PATH, creating missing folders and
  replacing an older version. It prints `ok saved`, or `err refused` or `err io`. The path ends at the
  first space; a `put` line with no space after the path prints `err command`.

Paths: up to 4 folders and then the document, such as `reports/2026/q3.txt`. `\` may be used instead of
`/`, and one `./` may come in front. Each name is letters, digits, `.`, `_` or `-`, 1 to 64 bytes, and
never starts with a dot. Anything else is `err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, so a symlink in any folder or document
place of a path is `err refused`. Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
