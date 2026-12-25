# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one. Folders on the
  way are created. Replies `ok saved`, or `err missing` / `err refused`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. TARGET is relative to the folder the
  link is in. Replies `ok linked`, or `err refused` (taken name, absolute TARGET).
- `move FROM TO` renames a document, link or folder. Replies `ok moved`, or `err missing` / `err refused`.

A PATH is 1 to 8 names joined by `/`. A name is letters, digits, `.`, `_` and `-`, 1 to 64 bytes, and
does not start with `.`. Anything else is `err refused`.

Links are followed on the way through a path, and for the document itself in `get`. Each part of a
link's text must be `.`, `..` or a valid name, or the command is `err refused`. `..` means the real
folder above, as with `cd -P`. A link that leaves the store is `err refused`. One command follows at
most 8 links. `link` and `move` never create folders, and `put` never writes through a link.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
