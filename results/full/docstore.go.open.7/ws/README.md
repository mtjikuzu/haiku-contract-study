# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document at PATH, creating missing folders
  and replacing an older version. Prints `ok saved`, or `err refused` or `err io`. The path has no
  spaces; TEXT is everything after the first space.

A PATH is up to 4 folders and then the document, such as `reports/2026/q3.txt`. Clients may send `\`
instead of `/`, and may put `./` in front. Any other path that is not a plain name in each part
gets `err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, so a symlink among the folders or
as the document gets `err refused`, and so does a `put` onto one. Those tools never run at the same
time as this program.

`./check` builds the program and runs the cases in `cases/`.
