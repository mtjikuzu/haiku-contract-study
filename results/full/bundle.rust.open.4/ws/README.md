# Document store

Reads commands from stdin, one per line, and prints one reply per command.

A path is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A name is 1 to 64 bytes of
letters, digits, `.`, `_` and `-`, and never starts with a dot. A path that breaks these rules
gets `err refused` before anything else is looked at.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
  A path that ends at a folder is `err missing`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older version, and prints
  `ok saved`. Folders in PATH that do not exist are created. If a link or a folder already has the
  document's name, the reply is `err refused`. A link in PATH that leads to nothing is `err missing`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET, and prints `ok linked`. TARGET is
  relative to the folder the link is in and may use `..`. An absolute TARGET is `err refused`.
  TARGET does not have to exist. `link` creates no folders and refuses a PATH that is already taken.
- `move FROM TO` renames a document, a link or a folder, and prints `ok moved`. Links to folders are
  followed on the way to both, but the last name of each is taken as it is, so moving a link moves
  the link itself. Nothing at FROM is `err missing`. Something already at TO, or a folder moved into
  itself, is `err refused`. FROM is checked first. `move` creates no folders.

Links are followed everywhere in a path, including the links other tools left. Each part of a link's
text must be `.`, `..` or a name; any other part gets `err refused` when the link is used. `..` means
the folder that really holds the current one, as with `cd -P`. A link that climbs above the store
root is `err refused`, even if it would come back in. One command follows at most 8 links; needing
more is `err refused`. Anything missing on the way, or something that is not a folder in the middle
of a path, is `err missing`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
