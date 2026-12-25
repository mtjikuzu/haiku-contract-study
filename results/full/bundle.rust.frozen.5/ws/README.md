# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one. Replies `ok saved`.
  Missing folders in PATH are created. A link or folder with the document's name gives `err refused`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Replies `ok linked`. An absolute
  TARGET gives `err refused`. Folders in PATH must exist, and PATH must be free.
- `move FROM TO` renames a document, link or folder. Replies `ok moved`. FROM must exist, TO must be
  free, and a folder may not move into itself.

A PATH is 1 to 8 names joined by `/`, each following the naming rules; anything else is `err refused`.
Links are followed by the program itself, never by the OS. A link's text may use `.`, `..` and plain
names only, and must stay inside the store (`..` is the folder that really holds the current one).
One command follows at most 8 links.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
