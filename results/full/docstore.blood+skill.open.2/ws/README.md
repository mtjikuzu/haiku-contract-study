# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT followed by a newline as the document at PATH, creating missing folders and
  replacing an older version. It prints `ok saved`, or `err refused` or `err io`.

A PATH is up to 4 folders and then the document name, such as `reports/2026/q3.txt`. A `\` is a separator
as well as `/`, and one leading `./` is dropped, so `.\reports\2026\q3.txt` is the same document. Each
part is a plain name (see `contract.blood`); TEXT may contain spaces. A PATH that is not acceptable
(for example `..`, a dot-name, an absolute path, or more than 4 folders) prints `err refused`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed, in any folder of a PATH or as the
document itself (a symlink there is `err refused`). Those tools never run at the same time as this program.

A `get` of a path through a missing folder, or of a folder itself, is `err missing`. A `put` onto a
folder, or through a file or symlink standing where a folder should be, is `err refused`. `put` needs the
store folder (`root`) to exist already.

`./check` builds the program and runs the cases in `cases/`.
