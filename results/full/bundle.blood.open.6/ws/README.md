# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as that document, replacing an older version. Prints `ok saved`.
- `link PATH TARGET` makes PATH a symlink holding the text TARGET. Prints `ok linked`.
- `move FROM TO` renames a document, a link or a whole folder. Prints `ok moved`.

## Paths

A path is 1 to 8 names with `/` between them, such as `reports/2026/q3.txt`. A name follows the
naming rules below. Any other path gets `err refused`, before anything else is looked at.

- Only `put` creates anything: the folders its PATH names that do not exist. Any other missing
  folder on the way is `err missing`, and so is anything in the middle of a path that is not a folder.
- `get` follows links, both for folders on the way and for the document itself.
- `put` follows links to folders on the way. The document's own name is never followed: if a link
  or a folder already has that name, the reply is `err refused`. A link that leads to nothing is
  `err missing`.
- `link` creates no folders, and refuses a PATH that is already taken. TARGET is relative to the
  folder the link is in and may use `..`. An absolute TARGET is `err refused`. TARGET does not have
  to exist yet.
- `move` follows links to folders on the way to both FROM and TO, but the last name of each is taken
  as it is, so moving a link moves the link itself. Nothing at FROM is `err missing`. Something
  already at TO, or a folder moved into itself, is `err refused`. FROM is looked at first.

## Links

Other tools also leave symlinks in the store, of every kind. The rules:

- Each part of a link's text is `.`, `..` or a name that follows the naming rules. A link with any
  other part gets `err refused` when it is used.
- `..` means the folder that really holds the current one, as `cd -P` gives it.
- A link that leads out of the store gets `err refused`, even if it would come back in.
- One command follows at most 8 links; needing more is `err refused`.
- Anything missing on the way is `err missing`.

## Names

Letters, digits, `.`, `_` and `-` only, 1 to 64 bytes, and never starting with a dot.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
