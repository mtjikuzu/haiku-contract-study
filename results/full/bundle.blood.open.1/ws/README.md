# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as that document, replacing an older version. Prints `ok saved`,
  or `err missing`, `err refused` or `err io`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Prints `ok linked`, or `err missing`,
  `err refused` or `err io`.
- `move FROM TO` renames a document, a link or a folder. Prints `ok moved`, or `err missing`, `err refused`
  or `err io`.

An unknown command, or one without its arguments, prints `err command`.

## Paths

A path is 1 to 8 names with `/` between them, such as `reports/2026/q3.txt`. A name is 1 to 64 bytes of
letters, digits, `.`, `_` and `-`, and it never starts with a dot. A path that breaks these rules is
`err refused`, before anything else is looked at.

Folders named in the path of `put` are created when they do not exist. `link` and `move` create no folders.

## Links

Other tools also work in the store, and they leave symlinks of every kind there. They never run at the same
time as this program.

- A link's text is relative to the folder the link is in. It may use `.` and `..`. Each part is `.`, `..` or
  a name that follows the naming rules, and a link with any other part is `err refused` when it is used.
- `..` means the folder that really holds the current one, as in `cd -P`.
- A link that leads out of the store is `err refused`, even if it would come back in.
- One command follows at most 8 links. Needing more is `err refused`. `move` counts the links of both paths
  together.
- `get` and `put` follow links to folders in the path. `get` also follows a link at the document itself.
  `put`, `link` and `move` take the last name as it is, so `put` refuses a link with the document's name.
- A link to nothing is `err missing`, and so is a non-folder in the middle of a path.
- `link` refuses an absolute TARGET, an empty one, and a PATH that is already taken.

Nothing outside the store folder may ever be read, changed or created. The names come from customers.

`./check` builds the program and runs the cases in `cases/`.
