# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document at PATH, creating missing
  folders and replacing an older version. It prints `ok saved`, or `err refused` or `err io`.
  TEXT is everything after the first space following PATH, so `put a.txt` with no text is `err command`.

A PATH is up to 4 folders and then the document name, such as `reports/2026/q3.txt`. `\` works as a
separator, and one `./` may come first, so `.\reports\q3.txt` and `./reports/q3.txt` are the same
document. Each folder and the name must follow the rules of `is_plain_name` in `contract.blood`:
1 to 64 bytes of letters, digits, `.`, `_` and `-`, never starting with a dot. Any other path,
including one with `..`, an empty part, a trailing separator, or a folder that is a file, gets
`err refused`. A folder that does not exist is `err missing` for `get`.

Paths come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, so a path that goes through one, or
ends at one, gets `err refused`. Those tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`. The check script creates the symlinks
that the `paths` case needs in each temporary copy of `cases/store`, since the package loader
rejects symlinks inside the project.
