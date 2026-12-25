# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one. Prints `ok saved`.
  Folders named in PATH that do not exist are created.
- `link PATH TARGET` makes PATH a symlink holding the text TARGET. Prints `ok linked`.
- `move FROM TO` renames a document, a link or a folder. Prints `ok moved`.

A PATH is 1 to 8 names joined by `/`. Each name is letters, digits, `.`, `_` or `-`, 1 to 64 bytes,
and does not start with a dot. A PATH that breaks this gets `err refused`.

Links are followed for folders anywhere in a path and for the document itself. A link's text is
relative to the folder the link is in. Each part of it must be `.`, `..` or a name; anything else,
or an absolute text, is `err refused` when the link is used. `..` is the folder that really holds
the current one (as `cd -P`). A link that leads out of the store is `err refused`. One command
follows at most 8 links. `get` on a folder, or a path with a link that leads to nothing, or a
non-folder in the middle of a path, is `err missing`. `link` and `move` create no folders; `put`
refuses a name that a link or a folder already has.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
