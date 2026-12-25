# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one. Folders in PATH
  that do not exist are created. Replies `ok saved`, or `err missing` or `err refused`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Replies `ok linked`, or `err missing`
  or `err refused`. TARGET is relative to the folder the link is in; an absolute one is refused.
- `move FROM TO` renames a document, link or folder and replies `ok moved`, or `err missing` or
  `err refused`. Links to folders are followed on the way; the last name of each is taken as is.

A PATH is 1 to 8 names joined by `/`, each a plain name (see `contract.blood`). A path that breaks
this gets `err refused`. Links are followed for folders and for the document itself, at most 8 per
command. Each part of a link's text must be `.`, `..` or a plain name, and `..` is the physical
parent, as with `cd -P`. Any link that would lead out of the store is `err refused`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
