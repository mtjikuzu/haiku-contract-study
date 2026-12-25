# Document store

Reads commands from stdin, one per line, and prints one reply per command.

A path is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. Each name follows the naming rules in
`src/contract.rs`. A path that breaks them gets `err refused`.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one. Folders named in PATH that
  do not exist are created. Replies `ok saved`.
- `link PATH TARGET` makes PATH a symlink holding TARGET. TARGET is relative to the folder the link is in, may
  use `..`, and need not exist. An absolute TARGET gets `err refused`. Replies `ok linked`. Creates no folders.
- `move FROM TO` renames a document, link or folder. The last name of each path is taken as it is, so moving a
  link moves the link. Replies `ok moved`. Creates no folders. A folder moved into itself gets `err refused`.

Links are followed in folders anywhere in a path, and for the document itself in `get`. Each part of a link's
text must be `.`, `..` or a plain name, otherwise the command gets `err refused`. `..` means the real parent
folder, as with `cd -P`. Nothing may be read, changed or created outside the store folder, so a link that
leads out of it gets `err refused`. One command follows at most 8 links.

Other errors: a missing name, or something that is not a folder in the middle of a path, gives `err missing`.
`get` of a folder gives `err missing`. `put` onto a name held by a link or a folder gives `err refused`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
