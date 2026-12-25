# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as that document, replacing an older version. Replies
  `ok saved`, or `err missing`, `err refused` or `err io`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Replies `ok linked`, or `err missing`
  or `err refused`.
- `move FROM TO` renames a document, a link or a folder. Replies `ok moved`, or `err missing`,
  `err refused` or `err io`.

Any other line gets `err command`. A line with a missing argument (for example `move FROM` with no
TO) also gets `err command`. Everything after the first space is the argument, so TEXT and TARGET
may contain spaces.

## Paths

A path is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A name is 1 to 64 bytes of
letters, digits, `.`, `_` and `-`, and never starts with a dot. A path that breaks these rules gets
`err refused` before anything else is looked at.

## Links

Other tools leave symlinks in the store, and this program follows them.

- A link's text is relative to the folder the link is in, and may use `..`. `link` refuses an
  absolute TARGET, but accepts any relative TARGET, even one that does not exist yet.
- Each part of a link's text must be `.`, `..` or a name that follows the naming rules. A link
  with any other part gets `err refused` when it is used.
- `..` means the folder that really holds the current one, as `cd -P` does. A walk that would go
  above the store root gets `err refused`, even if it would come back in.
- One command follows at most 8 links. A ninth gets `err refused`.
- A link that leads to nothing, or a file where a folder is needed, gets `err missing`.
- `get` follows the document's own link. `get` that ends at a folder gets `err missing`.
- `put` follows links to folders, but refuses a PATH whose last name is already a link or a folder.
- `put` creates folders that the user named and that do not exist. `link` and `move` create none.
- `move` follows links to folders on the way to FROM and TO, but moves the last name itself: moving a
  link moves the link. A folder cannot be moved into itself, and nothing can be moved onto an
  existing name.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
