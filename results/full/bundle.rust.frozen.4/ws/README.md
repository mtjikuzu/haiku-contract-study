# Document store

Reads commands from stdin, one per line, and prints one reply per command.

A path is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. Each name follows the naming rules
in `src/contract.rs`. A path that breaks them is `err refused`, before anything else is looked at.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one. It replies `ok saved`.
  Folders in PATH that do not exist are created. A link or folder already named PATH is `err refused`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET, and replies `ok linked`. TARGET is relative
  to the folder the link is in. An absolute TARGET is `err refused`. No folders are created.
- `move FROM TO` renames a document, link or folder and replies `ok moved`. Links to folders are followed
  on the way to both paths, but the last name of each is taken as it is. A folder cannot move into itself.

Links are followed in folders and in the document itself, the way `cd -P` would walk them. `..` means the
real folder above. Each part of a link's text must be `.`, `..` or a name, or the link is `err refused`.
A link that leads out of the store is `err refused`. One command follows at most 8 links.

Anything missing on the way, or something that is not a folder in the middle of a path, is `err missing`.
A `get` that ends at a folder is `err missing`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
