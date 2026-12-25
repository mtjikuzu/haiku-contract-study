# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one. Replies `ok saved`.
- `link PATH TARGET` makes PATH a symlink holding the text TARGET. Replies `ok linked`.
- `move FROM TO` renames a document, a link or a folder. Replies `ok moved`.

A line that is not one of these commands gets `err command`.

## Paths

A path is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A name is 1 to 64 bytes of letters,
digits, `.`, `_` and `-`, and never starts with a dot. A path that breaks these rules gets `err refused`
before anything else is looked at. Anything missing on the way, or a non-folder in the middle of a path,
is `err missing`. A `get` that ends at a folder is `err missing`.

## Folders and links

- `put` creates the folders its path names that do not exist. `link` and `move` create none.
- A link's TARGET is relative to the folder the link is in, and may use `..`. An absolute TARGET is refused.
- `get`, `put` and `move` follow links to folders along the path. `get` also follows a link that is the
  document itself. `move` moves a link as itself, and `link` refuses a PATH that is already taken.
- Each part of a link's text must be `.`, `..` or a name. A link with any other part is refused when it is used.
- `..` means the folder that really holds the current one, as in `cd -P`. Leaving the store is refused,
  even if the path would come back in.
- One command follows at most 8 links; needing more is `err refused`.
- `put` on a name held by a link or a folder is `err refused`. A link that leads to nothing is `err missing`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
