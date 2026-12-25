# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document at PATH, creating missing folders
  and replacing an older version. It prints `ok saved`, or `err refused` or `err io`.
  TEXT is everything after the first space. A line with no space after PATH prints `err command`.

A PATH is up to 4 folders and then the document, such as `reports/2026/q3.txt`. Each part is a plain
name: letters, digits, `.`, `_` and `-`, 1 to 64 bytes, never starting with a dot. So `..`, `.` in the
middle and absolute paths are refused. Old Windows clients may send `\` instead of `/`, and one leading
`./` is dropped. Any other unacceptable PATH gets `err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed or replaced. A folder that is a link,
or a plain file where a folder should be, is refused. Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`. A case may have a `.links` file: each line
is `NAME TARGET`, and `check` creates those symlinks in the copy of `cases/store` it runs against.
Symlinks cannot sit in the package tree itself, because the Blood loader rejects them.
