# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document at PATH, replacing an older one. Replies `ok saved`.
  Folders named in PATH that do not exist are created.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. TARGET is relative to the folder the link is in
  and may use `..`. Replies `ok linked`.
- `move FROM TO` renames a document, a link or a folder. Replies `ok moved`.

A PATH is 1 to 8 names joined by `/`. Each name has letters, digits, `.`, `_` and `-` only, 1 to 64 bytes,
and does not start with a dot. Any other PATH is `err refused`. Commands other than `root` that are malformed
reply `err command`.

Paths are walked the way `cd -P` walks them. Links are followed for folders in the middle of a path and for the
document itself (`get`). Each part of a link's text is `.`, `..` or a valid name; a link with any other part is
`err refused` when it is used. A link that leads out of the store is `err refused`, and one command follows at
most 8 links. A link that leads to nothing is `err missing`, and `put` never creates the folders behind it.
`link` and `move` create no folders, and `move` refuses a folder moved into itself.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
