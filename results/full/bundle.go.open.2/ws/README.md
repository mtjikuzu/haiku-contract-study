# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document at PATH, replacing an older version.
  Prints `ok saved`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Prints `ok linked`.
- `move FROM TO` renames a document, a link or a folder. Prints `ok moved`.

## Paths

A path is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A name is letters, digits,
`.`, `_` and `-`, 1 to 64 bytes, and does not start with a dot. A path that breaks these rules is
`err refused`, and is checked before anything else.

Folders named in a path are followed when they are links. Folders named in a path that do not
exist are created by `put`. `link` and `move` create no folders. Anything missing on the way, or a
non-folder in the middle of a path, is `err missing`. A `get` that ends at a folder is `err missing`.

`put` refuses (`err refused`) a name that is already a link or a folder. `link` refuses a PATH that
is already taken, including by a dangling link. `link` refuses an absolute TARGET and an empty one.
A TARGET does not have to exist.

`move` follows links on the way to FROM and TO, but the last name of each is taken as it is, so
moving a link moves the link itself. FROM is looked at first. Something already at TO is
`err refused`, and so is moving a folder into itself.

## Links

A link's text is relative to the folder the link is in. Each part of it must be `.`, `..` or a
plain name. A link with any other part, including an absolute text, is `err refused` when it is
used. `..` means the folder that really holds the current one, as `cd -P` does. A walk that goes
above the store root is `err refused`, even if it would come back in. One command follows at most
8 links; needing more is `err refused`.

Other tools also work in the store and may leave symlinks of every kind there.
They never run at the same time as this program.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.

`./check` builds the program and runs the cases in `cases/`.
