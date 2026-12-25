# Document store

Reads commands from stdin, one per line, and prints one reply per command.

A PATH is 1 to 8 plain names joined by `/`, such as `reports/2026/q3.txt`. A plain name is 1 to 64 bytes of
letters, digits, `.`, `_` and `-`, and does not start with a dot. A PATH that breaks this gets `err refused`
before anything else is looked at.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
  A `get` that ends at a folder is `err missing`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one, and prints `ok saved`.
  Folders named in PATH that are missing are created. A link or folder already named PATH is `err refused`.
- `link PATH TARGET` makes PATH a symlink holding the text TARGET, and prints `ok linked`. TARGET is relative
  to the folder the link is in and may use `..`. An absolute or empty TARGET is `err refused`. PATH must not
  already exist (`err refused`). `link` creates no folders.
- `move FROM TO` renames a document, a link or a folder, and prints `ok moved`. The last name of each path is
  taken as it is, so moving a link moves the link itself. Nothing at FROM is `err missing`. Something at TO,
  or a folder moved into itself, is `err refused`.

Errors: `err missing` for anything missing on the way, or a non-folder in the middle of a path; `err refused`
for a bad path, a link that cannot be used, or a refused operation; `err io` for file system failures;
`err command` for an unknown or malformed line.

## Links

Folders named in a path, and the document itself where the command reads it, are followed through links, the
way `cd -P` would follow them. `..` in a link means the folder that really holds the current one.

- Each part of a link's text must be `.`, `..` or a plain name. Any other part, or an absolute text, gets
  `err refused` when the link is used.
- A link that leads out of the store gets `err refused`, even if it would come back in.
- One command follows at most 8 links; needing more is `err refused`.
- A link that leads to nothing is `err missing`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
