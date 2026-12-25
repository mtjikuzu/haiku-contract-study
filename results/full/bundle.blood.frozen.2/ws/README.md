# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older version. Folders in
  PATH that do not exist are created. Prints `ok saved`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Prints `ok linked`.
- `move FROM TO` renames a document, a link or a folder. Prints `ok moved`.

A PATH is 1 to 8 names joined by `/`. Each name uses letters, digits, `.`, `_` and `-`, is 1 to 64
bytes, and does not start with `.`. A PATH that breaks these rules gets `err refused`.

Folders in a path may be links. Commands follow them, and so does `get` for the document itself. A
link's text is relative to the folder the link is in and may use `.` and `..`. Each part must be
`.`, `..` or a name; a link with any other part is refused when it is used. A link that leads out of
the store is refused, and one command follows at most 8 links.

A missing name on the way, or a file where a folder should be, gives `err missing`. A `get` that
ends at a folder is `err missing`. `put` and `link` refuse a PATH whose last name is already taken
by a folder or a link, and `move` refuses a TO that is taken or a folder moved into itself. `link`
and `move` create no folders, and `move` checks FROM first. A TARGET that is absolute is refused.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
