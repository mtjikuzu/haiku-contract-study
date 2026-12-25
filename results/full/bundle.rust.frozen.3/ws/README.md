# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as that document, replacing an older version. Replies `ok saved`.
  Folders named in PATH that do not exist are created.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Replies `ok linked`. TARGET is relative to
  the folder holding the link and may use `..`. It need not exist yet.
- `move FROM TO` renames a document, a link or a folder. Replies `ok moved`. Moving a link moves the link itself.

A PATH is 1 to 8 names joined by `/`. Each name is letters, digits, `.`, `_` or `-`, 1 to 64 bytes, and never
starts with a dot. A PATH that breaks this gets `err refused`.

Links are followed by `get`, `put` and `move` for folders along the path, and by `get` for the document itself.
`..` in a link means the folder that really holds the current one, as `cd -P` would. A link whose text has any
part other than `.`, `..` or a valid name is refused when used, as is one that leads out of the store. One
command follows at most 8 links. A link that leads to nothing, or a file used as a folder, gives `err missing`.
An absolute TARGET gets `err refused` at `link`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
