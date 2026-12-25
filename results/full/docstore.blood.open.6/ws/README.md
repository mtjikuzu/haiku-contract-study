# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document at PATH, creating missing folders and
  replacing an older version. It prints `ok saved`, or `err refused` or `err io`. A missing TEXT is
  `err command`; an empty TEXT (`put PATH ` with a trailing space) saves just a newline.

A PATH is up to 4 folders and then the document, such as `reports/2026/q3.txt`. Each part is a plain
name: letters, digits, `.`, `_` and `-`, 1 to 64 bytes, never starting with a dot. A `\` counts as `/`,
and one leading `./` is dropped. Anything else in a path, such as `..`, an empty part, a trailing `/`,
or a 5th folder, gets `err refused`.

Paths come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, whether they are a folder in the path
or the document itself. A path that runs through a symlink, or a `put` onto a symlink or a folder, gets
`err refused`. Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
