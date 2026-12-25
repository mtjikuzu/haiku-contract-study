# Document store

Reads commands from stdin, one per line, and prints one reply per command.

A **path** is 1 to 8 names joined with `/`, such as `reports/2026/q3.txt`. A **name** is 1 to 64 bytes
of letters, digits, `.`, `_` and `-`, and never starts with a dot. Any path that breaks these rules
gets `err refused`, before anything else is looked at.

- `root PATH` sets the store folder. No reply. The folder must exist.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
  A path that ends at a folder is `err missing`.
- `put PATH TEXT` saves TEXT and a newline as that document, replacing an older version. It prints
  `ok saved`. Folders named in PATH that do not exist are created.
- `link PATH TARGET` makes PATH a symlink holding the text TARGET, and prints `ok linked`. TARGET is
  relative to the folder the link is in, and may use `..`. An absolute TARGET is `err refused`. TARGET
  need not exist yet. `link` creates no folders, and refuses a PATH that is already taken.
- `move FROM TO` renames a document, a link or a whole folder, and prints `ok moved`. Nothing at FROM is
  `err missing`. Something already at TO, or a folder moved into itself, is `err refused`. `move` creates
  no folders.

Every command except `root` takes paths. Along the way:

- Folders are followed through links. `put`, `link` and `move` create no folder through a link.
- `..` means the folder that really holds the current one, as `cd -P` does. A link, or a path, that
  leads out of the store is `err refused`, even if it would come back in.
- Each part of a link's text must be `.`, `..` or a name. A link with any other part is `err refused`
  when it is used.
- A command follows at most 8 links; needing more is `err refused`.
- A link in the middle of a path that leads to nothing, or to something that is not a folder, is
  `err missing`. A link or folder that already has the name of a document is `err refused` for `put`.

Nothing outside the store folder may ever be read, changed or created. Other tools also work in the
store, and they leave symlinks of every kind there. They never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
