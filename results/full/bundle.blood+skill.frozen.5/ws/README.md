# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one, and prints `ok saved`.
  Folders in PATH that do not exist are created.
- `link PATH TARGET` makes PATH a symlink holding TARGET and prints `ok linked`. TARGET is relative to
  the folder the link is in (it may use `..`). It does not have to exist yet. An absolute TARGET is refused.
  `link` creates no folders and refuses a PATH that is already taken.
- `move FROM TO` renames a document, a link or a folder and prints `ok moved`. Moving a link moves the
  link itself.

A PATH is 1 to 8 names joined by `/`. A name is 1 to 64 letters, digits, `.`, `_` or `-`, and never starts
with a dot. Anything else is `err refused`.

Paths go through links to folders, and `get` follows a link to the document itself. A link's text may only
contain `.`, `..` and plain names, otherwise it is `err refused` when used. `..` means the folder that
really holds the current one (as `cd -P` does), and a link that leads out of the store is `err refused`.
One command follows at most 8 links. A missing name on the way, a link to nothing, or a file in the
middle of a path is `err missing`. `get` of a folder is `err missing`. A name already taken (by a link
or a folder, for `put`; by anything, for `link` and `move`) is `err refused`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
