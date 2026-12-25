# Document store

Reads commands from stdin, one per line, and prints one reply per command.

A path is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A name is 1 to 64 bytes of letters,
digits, `.`, `_` and `-`, and never starts with a dot. A path that breaks these rules gets `err refused`.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one, and prints `ok saved`.
  Folders in PATH that do not exist are created. A link or folder already named PATH gets `err refused`.
- `link PATH TARGET` makes PATH a symlink holding TARGET and prints `ok linked`. TARGET is relative to the
  folder the link is in and may use `..`. An absolute or empty TARGET gets `err refused`. TARGET need not exist.
- `move FROM TO` renames a document, a link or a folder and prints `ok moved`. Something already at TO, or a
  folder moved into itself, gets `err refused`.

Links in folders are followed by every command, and `..` in a link means the real parent folder (as `cd -P`).
A link part that is not `.`, `..` or a plain name, and any link that leads out of the store, gets `err refused`
when it is used. One command follows at most 8 links. Anything missing on the way, or a non-folder in the
middle of a path, is `err missing`. `get` on a folder is `err missing`. `link` and `move` create no folders.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
