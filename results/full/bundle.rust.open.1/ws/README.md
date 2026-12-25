# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one. Prints `ok saved`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Prints `ok linked`.
- `move FROM TO` renames a document, link or folder. Prints `ok moved`.

A PATH is 1 to 8 names joined by `/`. A name is 1 to 64 bytes of letters, digits, `.`, `_` and `-`, and
never starts with a dot. Anything else is `err refused`, checked before anything else.

Links: `link` accepts any relative TARGET (an absolute one is refused). A link's text is checked only when
it is used: each part must be `.`, `..` or a name. `..` is the real parent, as with `cd -P`, so a walk
that would leave the store is `err refused`, even if it comes back in. One command follows at most 8
links. `get` follows links to the document too. `put`, `link` and `move` follow links only in the folders
of their path, and never the last name.

Errors: a missing name, or a non-folder in the middle of a path, is `err missing`. `put` creates missing
folders; `link` and `move` do not. `put` onto a link or folder name is `err refused`; `link` onto any
existing name is `err refused`; `move` onto an existing name, or a folder into itself, is `err refused`.
A `get` that ends at a folder is `err missing`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
