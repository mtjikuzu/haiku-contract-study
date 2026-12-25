# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one. Folders in PATH
  that do not exist are created. Replies `ok saved`.
- `link PATH TARGET` makes PATH a symlink holding the text TARGET. TARGET is relative to the folder
  the link is in. Replies `ok linked`. Creates no folders and refuses a PATH that is already taken.
- `move FROM TO` renames a document, a link or a folder. Replies `ok moved`. Creates no folders.
  Refuses a TO that is taken, and a folder moved into itself.

A path is 1 to 8 names joined by `/`. A name is 1 to 64 letters, digits, `.`, `_` or `-`, and does not
start with a dot. A path that breaks this gets `err refused` before anything else is looked at.

Links are followed for the folders in a path, and for the document in `get` and `put`. `put`, `link`
and `move` never follow the last name of their path. A link's text may only use `.`, `..` and names
that follow the naming rules, or the link is refused when it is used. `..` is the folder that really
holds the current one, as with `cd -P`. A link that leads out of the store is refused. One command
follows at most 8 links.

Missing things on the way, and a non-folder in the middle of a path, are `err missing`. A `get` that
ends at a folder is `err missing`. A link that leads to nothing is `err missing`, and `put` never
creates folders through a link.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
