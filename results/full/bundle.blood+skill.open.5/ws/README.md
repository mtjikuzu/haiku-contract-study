# Document store

Reads commands from stdin, one per line, and prints one reply per command.

A path is 1 to 8 plain names joined by `/`, such as `reports/2026/q3.txt`. A plain name is 1 to 64
bytes of letters, digits, `.`, `_` and `-`, and never starts with a dot. A path that breaks this is
`err refused`, before anything else is looked at.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one. Folders on the
  way are created. Replies `ok saved`. A link or folder already at the name is `err refused`; a link
  that leads to nothing is `err missing`.
- `link PATH TARGET` makes PATH a symlink holding TARGET, and replies `ok linked`. TARGET is relative
  to the folder the link is in and may use `..`. An absolute TARGET is `err refused`. TARGET need not
  exist. `link` creates no folders and refuses a PATH already taken.
- `move FROM TO` renames a document, a link or a folder, and replies `ok moved`. Nothing at FROM is
  `err missing`. Something already at TO, or a folder moved into itself, is `err refused`. FROM is
  looked at first. `link` and `move` create no folders.

Every command follows links for the folders anywhere in its path. `get` also follows a link for the
document itself. The last name of a path is otherwise taken as it is: `put`, `link` and `move` never
follow it, so `move` moves a link itself. A link's text is walked here, not by the operating system:

- each part is `.`, `..` or a plain name; any other part is `err refused`, when the link is used;
- `..` is the folder that really holds the current one, as `cd -P` does;
- a link that leads out of the store is `err refused`, even if it would come back in;
- one command follows at most 8 links; needing more is `err refused`.

A `get` that ends at a folder is `err missing`, and so is anything missing on the way, or something
that is not a folder in the middle of a path.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
