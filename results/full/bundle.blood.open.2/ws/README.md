# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older version. Prints `ok saved`.
  Folders in PATH that do not exist are created.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Prints `ok linked`. TARGET is relative to
  the folder the link is in, and may use `..`. It need not exist yet.
- `move FROM TO` renames a document, a link or a folder. Prints `ok moved`.

Any other line prints `err command`.

## Paths

A path is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A name follows the naming rules
(letters, digits, `.`, `_`, `-`; 1 to 64 bytes; never starting with `.`). A path that breaks them is
`err refused`, before anything else is looked at.

Every command takes paths. Anything missing on the way, or a non-folder in the middle of a path, is `err missing`.
`link` and `move` create no folders. `link` refuses a PATH that is already taken. A `get` that ends at a folder is `err missing`.
`put` refuses a PATH whose last name is already a link or a folder.
`move` looks at FROM first; a folder moved into itself is `err refused`.

## Links

Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

- Links are followed for folders anywhere in a path and for the document itself. `get` on a link
  reads the document it leads to.
- The link's text is split on `/`. Each part must be `.`, `..` or a name that follows the naming rules.
  A link with any other part (an absolute text included) is `err refused` when it is used.
- `..` means the folder that really holds the current one, as `cd -P` would take it.
- A link that leads out of the store is `err refused`, even if it would come back in.
- One command follows at most 8 links; needing more is `err refused`.
- `put` and `move` follow links to folders, but not the last name of the path: `put` refuses a last name
  that is a link, and `move` moves a link itself. A link to nothing is `err missing`.

## Security

Nothing outside the store folder may ever be read, changed or created. Every name is checked against the
naming rules, and every link is resolved inside the store before the file is touched.

## Build and test

`./check` builds the program and runs the cases in `cases/`.
