# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document at PATH, creating missing folders
  and replacing an older version. It prints `ok saved`, or `err refused` or `err io`.
- Any other non-empty line prints `err command`.

A PATH is up to 4 folders and then the document, such as `reports/2026/q3.txt`. Each part is a plain
name: letters, digits, `.`, `_` and `-`, 1 to 64 bytes, never starting with a dot. `\` works like `/`,
and one leading `./` is dropped. Anything else in a PATH (an empty part, `..`, a leading `/`) gets
`err refused`. In `put`, the PATH ends at the first space, and TEXT is the rest of the line.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, so a symlinked folder on the way to a
document, or a symlink at the document's own place, gets `err refused`. A folder in the way that is a
plain file is `err missing` for `get`, and `err refused` for `put`. A folder at the document's place
is `err missing` for `get`, and `err refused` for `put`. Those tools never run at the same time as
this program.

`./check` builds the program and runs the cases in `cases/`.
