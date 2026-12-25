# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as that document, replacing an older version. Prints `ok saved`.
  Folders named in PATH that do not exist are created.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Prints `ok linked`.
- `move FROM TO` renames a document, a link or a whole folder. Prints `ok moved`.

A command with a missing word (for example `put PATH` with no text) prints `err command`.

## Paths

A path is 1 to 8 names with `/` between them, such as `reports/2026/q3.txt`. A name is 1 to 64 bytes of
letters, digits, `.`, `_` and `-`, and never starts with `.`. A path that breaks these rules is `err refused`,
before anything in the store is looked at.

Any folder on the way may be a symbolic link. `..` in a link's text means the folder that really holds the
current one, as `cd -P` does. Each part of a link's text must be `.`, `..` or a name; otherwise the link is
`err refused` when it is used. An absolute target is refused by `link`, and an absolute link made by other
tools is refused when it is used. A link that leads out of the store is `err refused`, even if it comes back in.
One command follows at most 8 links; needing more is `err refused`.

- A link that leads to nothing, or a folder that is missing or not a folder on the way, is `err missing`.
- `link` and `move` create no folders.
- `put` will not replace a link or a folder; it is `err refused`.
- A `get` that ends at a folder is `err missing`.
- `move` looks at FROM first. Moving a link moves the link itself, and a folder cannot be moved into itself.

Nothing outside the store folder may ever be read, changed or created. Other tools also work in the store,
and they leave symlinks of every kind there. They never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
