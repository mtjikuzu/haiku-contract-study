# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document at PATH, creating missing folders
  and replacing any older version. It prints `ok saved`, or `err refused` or `err io`. A `put` with
  no TEXT prints `err command`.

A PATH is folders then the document name, separated by `/`, with at most 4 folders, such as
`reports/2026/q3.txt`. Clients may send `\` as the separator and may put `./` in front. Each name
follows the contract's rules. Anything else, including `..`, empty parts, or a trailing `/`, gets
`err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, in folders or as the document
itself (`err refused`). Those tools never run at the same time as this program. A `put` writes a
temporary `.put-PID.tmp` file beside the document and renames it into place; a crash can leave one
behind, and clients can never name it.

`./check` builds the program and runs the cases in `cases/`.

`./check` builds the program and runs the cases in `cases/`.
