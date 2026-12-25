# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older version. Prints `ok saved`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Prints `ok linked`.
- `move FROM TO` renames a document, a link or a folder. Prints `ok moved`.

A PATH is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A name is letters, digits, `.`, `_`
and `-`, 1 to 64 bytes, and never starts with a dot. A PATH that breaks these rules gets `err refused`.
TEXT and TARGET are the rest of the line after the first space.

- `put` creates folders named in PATH that do not exist. It refuses a name that is already a link or a folder.
- `link` creates no folders and refuses a PATH that is already taken. TARGET must be relative and not empty.
  It may point at something that does not exist yet.
- `move` moves a link itself, not what it points to. It refuses a TO that is taken, and a folder moved into itself.

Links are followed on the way to a document or folder, for every command. A link's text is relative to the
folder the link is in. Each part must be `.`, `..` or a name; otherwise the command gets `err refused`.
`..` means the real parent, as with `cd -P`. A walk that leaves the store gets `err refused`, even if it
comes back in. One command follows at most 8 links; needing more gets `err refused`. A link that leads to
nothing gets `err missing`, and a folder that is missing in the middle of a path gets `err missing`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
