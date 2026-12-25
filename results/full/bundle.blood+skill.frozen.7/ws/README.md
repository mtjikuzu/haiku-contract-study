# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one. Prints `ok saved`.
  Folders in PATH that do not exist are created.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Prints `ok linked`.
- `move FROM TO` renames a document, a link or a folder. Prints `ok moved`.

Errors are `err missing`, `err refused` or `err io`, as above.

A PATH is 1 to 8 names joined by `/`. Each name follows the naming rules in `contract.blood`. Anything
else is `err refused`, checked before anything else.

Links: `get`, `put` and `move` follow links on the way to a folder, and `get` follows a link that is the
document itself. A link's text is relative to the folder the link is in, and it may use `..`. Each part of
the text must be `.`, `..` or a name that follows the naming rules, or the link is `err refused` when it is
used. `..` means the folder that really holds the current one (as `cd -P`), and no link may lead out of
the store. One command follows at most 8 links.

`link` and `move` create no folders. `link` refuses a PATH that is already taken. `put` refuses a PATH whose
last name is already a folder or a link. `move` takes the last name of FROM and TO as it is, so a link moves
as itself, and a folder cannot move into itself.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
