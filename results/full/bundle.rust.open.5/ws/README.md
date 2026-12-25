# Document store

Reads commands from stdin, one per line, and prints one reply per command.

A path is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A name is 1 to 64 bytes of
letters, digits, `.`, `_` and `-`, and never starts with a dot. A path that breaks these rules is
`err refused`, checked before anything else.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
  A path that ends at a folder is `err missing`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older version. Folders on
  the way that do not exist are created. Replies `ok saved`. If a link or a folder already has the
  document's name it is `err refused`; a link that leads to nothing on the way is `err missing`.
- `link PATH TARGET` makes PATH a symlink holding TARGET, and replies `ok linked`. TARGET is
  relative to the folder the link is in. An absolute TARGET is `err refused`. It creates no folders,
  and PATH must not already be taken (`err refused`).
- `move FROM TO` renames a document, a link or a folder, and replies `ok moved`. It creates no
  folders. Nothing at FROM is `err missing`. Something already at TO, or a folder moved into itself,
  is `err refused`.

Links are followed on the way through every folder in a path, and for the document itself, by
`get`, `put`, `link` and `move`. Each part of a link's text must be `.`, `..` or a plain name, or
the link is `err refused` when used. `..` means the folder that really holds the current one, as
`cd -P` does. A walk that would leave the store is `err refused`, even if it comes back in. One
command follows at most 8 links; needing more is `err refused`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`. Each case gets a fresh copy of
`cases/store`, which may hold symlinks of every kind.
