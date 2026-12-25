# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document at PATH, creating missing
  folders and replacing any older version. Prints `ok saved`, or `err refused` or `err io`.
  A `put` line with no space after PATH prints `err command`.

A PATH is up to 4 folders and then the document name, such as `reports/2026/q3.txt`. Each part
is a plain name: letters, digits, `.`, `_`, `-`, 1 to 64 bytes, not starting with a dot. A
backslash counts as `/`, and one leading `./` is dropped. Any other PATH prints `err refused`.

Paths come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, so a path that goes through a
symlink, or names one, gets `err refused`. Those tools never run at the same time as this program.

`put` writes a temporary file in the target folder and renames it into place, so a reader never
sees a half-written document.

`./check` builds the program and runs the cases in `cases/`.
