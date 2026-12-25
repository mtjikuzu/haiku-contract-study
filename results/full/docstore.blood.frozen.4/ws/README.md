# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves `TEXT` plus a newline as the document at `PATH`, creating missing folders
  and replacing an older version. It prints `ok saved`, or `err refused` or `err io`.

`PATH` is up to 4 folders and then the document name, such as `reports/2026/q3.txt`. A `\` counts
as `/`, and one leading `./` is dropped. Every part is a plain name (see `is_plain_name` in
`contract.blood`), so `..`, `.`, empty parts and absolute paths are refused.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, at any level of the path, and a
`put` onto one is refused. Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
