# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document at PATH, replacing an older version. Replies `ok saved`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Replies `ok linked`.
- `move FROM TO` renames a document, a link or a whole folder. Replies `ok moved`.

## Paths

A path is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. Each name is 1 to 64 bytes of
letters, digits, `.`, `_` and `-`, and never starts with a dot. A path that breaks these rules gets
`err refused` before anything else is looked at.

Folders in the middle of a path that do not exist are created by `put`; the other commands give
`err missing`. Anything missing on the way, or a document where a folder is needed, is `err missing`.
A `get` that ends at a folder is `err missing`.

## Links

Other tools also leave symlinks in the store, and `get`, `put`, `link` and `move` follow them:

- A link's text is relative to the folder holding the link. Each part must be `.`, `..` or a name
  that follows the naming rules. Any other part (an empty part, an absolute start) gets
  `err refused` when the link is used. `link` itself accepts any relative TARGET.
- `..` means the folder that really holds the current one, as in `cd -P`.
- A link that leads out of the store gets `err refused`, even if it would come back in.
- One command follows at most 8 links; needing more gets `err refused`.
- A link that leads to nothing gets `err missing`.
- `link` and `move` create no folders. `link` refuses a PATH that is already taken.
- `put` refuses a leaf that is a link or a folder. `move` renames the last name of FROM and TO as it
  is, so moving a link moves the link itself. Folders named in FROM and TO are followed.
- A folder cannot be moved into itself. FROM is checked first.
- FIFOs, sockets and devices are never read: they get `err refused`.

## Build and check

`./check` builds the program and runs the cases in `cases/`.
