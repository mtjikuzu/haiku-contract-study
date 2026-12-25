# Document store

Reads commands from stdin, one per line, and prints one reply per line.

A **path** is 1 to 8 plain names joined by `/`, such as `reports/2026/q3.txt`. A **plain name** is
letters, digits, `.`, `_` and `-`, 1 to 64 bytes, and does not start with a dot. A path that breaks
these rules gets `err refused` before anything else is looked at.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
  It follows links, including for the document itself.
- `put PATH TEXT` saves TEXT and a newline as that document, replacing an older version, and prints
  `ok saved`. Folders named in PATH that are missing are created. A link or folder that already has
  the document's name gives `err refused`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET, and prints `ok linked`. TARGET is
  relative to the folder the link is in and may use `..`; it need not exist. An absolute or empty
  TARGET gives `err refused`. `link` creates no folders and refuses a PATH that is already taken.
- `move FROM TO` renames a document, a link or a folder, and prints `ok moved`. Links to folders are
  followed on the way to both, but the last name of each is taken as it is. Nothing at FROM gives
  `err missing`; something at TO, or a folder moved into itself, gives `err refused`. FROM is looked
  at first.

Replies for a missing folder on the way, or a file where a folder is needed, are `err missing`.
A `get` that ends at a folder is `err missing`.

Links are followed like `cd -P`: `..` is the real parent folder. Each part of a link's text must be
`.`, `..` or a plain name, or the link gives `err refused` when it is used. A link that leads out of
the store gives `err refused`, even if it would come back in. One command follows at most 8 links;
needing more gives `err refused`. Pipes, devices and other non-file entries are not documents.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
