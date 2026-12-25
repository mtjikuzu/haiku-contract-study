# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older version, and prints `ok saved`.
  Folders named in PATH that do not exist are created.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET, and prints `ok linked`. TARGET must not be
  absolute. It does not have to exist yet, and it is resolved from the folder the link is in.
- `move FROM TO` renames a document, a link or a folder, and prints `ok moved`. The last name of each path is
  taken as it is, so moving a link moves the link itself.

A PATH is 1 to 8 names joined by `/`. A name is 1 to 64 letters, digits, `.`, `_` or `-`, and never starts with
a dot. A PATH that breaks these rules gets `err refused`. Anything missing on the way, or a non-folder in the
middle of a path, gets `err missing`. `link` and `move` create no folders. `link` refuses a PATH that is taken.

Links are followed like `cd -P`: a link's `..` is the folder that really holds the current one. Each part of a
link's text must be `.`, `..` or a name, or the link gets `err refused` when it is used. A walk that would
leave the store gets `err refused`, and one command follows at most 8 links.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
