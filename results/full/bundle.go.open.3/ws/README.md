# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document at PATH, replacing an older version. Replies `ok saved`.
- `link PATH TARGET` makes PATH a symlink holding the text TARGET. Replies `ok linked`.
- `move FROM TO` renames a document, a link or a folder. Replies `ok moved`.

A PATH is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A name is letters, digits,
`.`, `_` and `-`, 1 to 64 bytes, not starting with a dot. A PATH that breaks these rules gets
`err refused` before anything else is looked at.

Links:

- TARGET is relative to the folder the link is in, and may use `..`. An absolute or empty TARGET
  gets `err refused`. TARGET need not exist yet.
- Each part of a link's text must be `.`, `..` or a name. A link with any other part gets
  `err refused` when it is used.
- `..` means the folder that really holds the current one (as `cd -P`). Going above the store
  gets `err refused`, even if the path would come back in.
- One command follows at most 8 links. Needing more gets `err refused`.
- A link that leads to nothing gets `err missing`. `put` and `move` do not create folders through
  links, and `put` creates only the folders named in its own PATH.
- `put` and `link` refuse a name that is already taken by a link or a folder. `put` replaces an
  existing document. `move` takes the last name of FROM and TO as it is, so moving a link moves
  the link itself. A folder moved into itself gets `err refused`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
