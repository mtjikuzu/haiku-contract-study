# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document at PATH, creating missing folders and
  replacing an older version. It prints `ok saved`, or `err refused` or `err io`. A `put` line with
  no space after PATH prints `err command`.

A PATH is up to 4 folders and then the document, such as `reports/2026/q3.txt`. Each part is 1 to 64
bytes of letters, digits, `.`, `_` or `-`, and may not start with a dot. A `\` works as `/`, and one
leading `./` is dropped. Anything else (absolute paths, `..`, empty parts, a trailing `/`, too many
folders) gets `err refused`.

Paths come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, in any folder on the path or as the
document itself. Those tools never run at the same time as this program. A folder or document that is
a directory or a symlink is refused by `put`; `get` answers `err missing` for a directory.

`./check` builds the program and runs the cases in `cases/`. A case may have a `NAME.links` file
listing `NAME TARGET` symlinks to create in its copy of the store, because `blood` refuses symlinks
inside the package tree.
