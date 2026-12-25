# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document at PATH, creating missing
  folders and replacing an older version. It prints `ok saved`, or `err refused` or `err io`.
  A `put` with no space after PATH prints `err command`.

A PATH is up to 4 folders and then the document, such as `reports/2026/q3.txt`. A client may send
`\` instead of `/`, and may put `./` in front. Any other part that is not a plain name (for example
`..`, an empty part, or a leading dot) is `err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, in the folders of a path or as the
document itself. A path that goes through one is `err refused`. Those
tools never run at the same time as this program.

`contract.blood` and `package.blood` are fixed and must not be edited.

`./check` builds the program and runs the cases in `cases/`.
