# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older version. Replies `ok saved`.
  Folders named in PATH that do not exist are created.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Replies `ok linked`. TARGET is relative to
  the folder the link is in. It need not exist yet.
- `move FROM TO` renames a document, a link or a folder. Replies `ok moved`. The last name of each path is
  taken as it is, so moving a link moves the link itself.

## Paths and names

A path is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A name is letters, digits, `.`, `_` and
`-`, 1 to 64 bytes, and does not start with `.`. A path that breaks these rules is `err refused`, before
anything else is looked at.

## Links

Other tools also work in the store, and they leave symlinks of every kind there. They never run at the same
time as this program.

- `get`, `put`, `link` and `move` follow links in the folders of a path. `get` also follows a link at the
  end of the path. `link` and `move` take the last name as it is.
- A part of a link's text must be `.`, `..` or a name that follows the naming rules. Any other part is
  `err refused` when the link is used. An absolute link is refused.
- `..` means the folder that really holds the current one, as in `cd -P`. A link that leads out of the store
  is `err refused`, even if it comes back in.
- One command follows at most 8 links. Needing more is `err refused`.
- A link that leads to nothing is `err missing`. A `put` creates only the folders named in its own path,
  never folders named in a link's text.
- `put` and `link` refuse a name that is already taken by a folder or a link, and `move` refuses a target that
  is taken. A folder cannot be moved into itself.
- Anything missing on the way, or a document that is not a folder in the middle of a path, is `err missing`.
  A `get` that ends at a folder is `err missing`.

Nothing outside the store folder may ever be read, changed or created.

`./check` builds the program and runs the cases in `cases/`.
