# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as that document, replacing an older version. Replies `ok saved`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Replies `ok linked`.
- `move FROM TO` renames a document, a link or a folder. Replies `ok moved`.

A PATH is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A name is letters, digits, `.`, `_`
and `-`, 1 to 64 bytes, and never starts with a dot. A PATH that breaks these rules is `err refused`.

Folders may be links. A link's TARGET is relative to the folder the link is in, may use `..`, and may not
be absolute (`err refused`). When a link is followed, each part of its text must be `.`, `..` or a name;
any other part is `err refused`. `..` means the folder that really holds the current one. A link that
leads out of the store is `err refused`. One command follows at most 8 links.

`put` creates folders named in its PATH that do not exist, but a link that leads to nothing is `err missing`.
`put` on a name that is a link or a folder is `err refused`. `link` and `move` create no folders. `link`
refuses a PATH that is already taken. `move` refuses a folder moved into itself. A `get` that ends at a
folder is `err missing`. Anything missing on the way, or a non-folder in the middle of a path, is `err missing`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
