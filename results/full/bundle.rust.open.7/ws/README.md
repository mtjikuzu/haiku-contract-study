# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one. Folders named in
  PATH that do not exist are created. Replies `ok saved`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. TARGET is relative to the folder the
  link is in, and may use `..`. It need not exist yet. Replies `ok linked`.
- `move FROM TO` renames a document, a link or a folder. Replies `ok moved`. Creates no folders.

A PATH is 1 to 8 names joined by `/`. A name is letters, digits, `.`, `_` and `-`, 1 to 64 bytes, and
never starts with a dot. A PATH that breaks this gets `err refused` before anything else is looked at.

Links are followed in folders along the path and at the end of `get`, `put` and `move` (the last name of
`link` and `move` is taken as it is). Each part of a link's text must be `.`, `..` or a name; any other
part makes the link `err refused` when it is used. `..` is the folder that physically holds the current
one (as `cd -P`). A link that leads out of the store is `err refused`. One command follows at most 8
links. A link that leads to nothing is `err missing`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
