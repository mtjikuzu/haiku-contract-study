# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document at PATH, creating missing folders
  and replacing an older version. It prints `ok saved`, or `err refused` or `err io`. A line with no
  space after PATH prints `err command`. TEXT is everything after the first space, spaces included.

A PATH is up to 4 folders and then the document name, such as `reports/2026/q3.txt`. Each part is
1 to 64 bytes of letters, digits, `.`, `_` and `-`, and never starts with a dot, so `..` and `.` are
refused. `\` counts as `/`, and a leading `./` is dropped, so `.\reports\q3.txt` and
`./reports/q3.txt` are the same document. An empty part, such as a trailing or doubled `/`, is refused.
A PATH that is not acceptable gets `err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, in a folder of the path or in the
document itself. A path that goes through one, or a document that is one, gets `err refused`, and
`put` never writes through one. Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`. A case's `NAME.links` file, if it has
one, lists symlinks (`link target` per line) that `check` makes in that case's copy of the store,
since symlinks cannot be kept in the package tree.
