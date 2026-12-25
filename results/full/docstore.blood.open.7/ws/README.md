# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document at PATH, creating missing folders
  and replacing an older version. It prints `ok saved`, or `err refused` or `err io`. TEXT is everything
  after the first space. A line with no space after the path prints `err command`.
- Any other line prints `err command`.

A PATH is one to four folder names followed by a document name, joined by `/`, such as
`reports/2026/q3.txt`. Each name is 1 to 64 bytes of letters, digits, `.`, `_` and `-`, and never
starts with a dot. Old Windows clients send `\` instead of `/`, which works the same way. A `./` at the
front is ignored. Any other path, including an absolute path, `..`, an empty part, a trailing `/` or
a fifth folder, gets `err refused`. Nothing is written when a path is refused.

Paths come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, in any folder or as the document
itself. A `get` or `put` through one gets `err refused`. A folder in the way of a document (a file
where a folder should be) is `err missing` for `get` and `err refused` for `put`. Those
tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
