# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one. Replies `ok saved`.
  Folders in PATH that do not exist are created. A link or folder already named by PATH is `err refused`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Replies `ok linked`. An absolute TARGET,
  or an empty one, is `err refused`. PATH must not already exist, and no folders are created.
- `move FROM TO` renames a document, a link or a folder. Replies `ok moved`. Nothing at FROM is
  `err missing`. Something already at TO, or a folder moved into itself, is `err refused`.

A PATH is 1 to 8 names separated by `/`. Each name follows the naming rules in `src/contract.rs`.
A path that breaks them is `err refused`, before anything else is looked at.

Links are followed in folders on the way, and by `get` for the document itself. A link's text is relative
to the folder that holds the link. Each part of it must be `.`, `..` or a valid name, or the link is
`err refused` when used. `..` is the real parent folder. A link that leads out of the store is
`err refused`. One command follows at most 8 links. A walk that ends on a folder is `err missing` for `get`.
Anything missing on the way, or a non-folder in the middle of a path, is `err missing`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
