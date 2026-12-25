# Document store

Reads commands from stdin, one per line, and prints one reply per command.

A **path** is 1 to 8 names with `/` between them, such as `reports/2026/q3.txt`. Each name follows the
naming rules (letters, digits, `.`, `_`, `-`; 1 to 64 bytes; never starting with a dot). A path that
breaks them gets `err refused`, before anything else is looked at.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one. Folders named in
  PATH that do not exist are created. Replies `ok saved`.
- `link PATH TARGET` makes PATH a symbolic link whose text is TARGET. TARGET is relative to the folder
  the link is in and may use `..`; it need not exist yet. An absolute TARGET is refused. Replies `ok linked`.
- `move FROM TO` renames a document, a link or a folder. Replies `ok moved`.

Links are followed everywhere in a path, including the links other tools leave in the store. Each part
of a link's text must be `.`, `..` or a name that follows the naming rules, or the link is refused when
used. `..` means the folder that really holds the current one (as `cd -P`). A link that leads out of the
store is refused. One command follows at most 8 links.

Replies for `get`: a folder is `err missing`. For `put`, a link or folder with the document's name is
`err refused`. For `link`, a PATH that is already taken is `err refused`. `link` and `move` create no
folders. For `move`, FROM is checked first, and moving a folder into itself is `err refused`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
