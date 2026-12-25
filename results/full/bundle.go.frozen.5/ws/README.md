# Document store

Reads commands from stdin, one per line, and prints one reply per line.

A path is 1 to 8 names joined by `/`. A name is letters, digits, `.`, `_` and `-`, 1 to 64 bytes, and does not
start with a dot. A path that breaks these rules gets `err refused` before anything else is looked at.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one. Folders in PATH that do not
  exist are created. Prints `ok saved`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. TARGET is relative to the folder the link is in
  and may use `..`. It may not exist yet. Prints `ok linked`.
- `move FROM TO` renames a document, a link or a folder. Prints `ok moved`. Links to folders are followed on the
  way to both, but the last name of each is taken as it is.

Links are followed by `get`, `put` and `move` for the folders in a path, and by `get` for the document itself.
`..` means the folder that really holds the current one (as `cd -P` does). Each part of a link's text must be
`.`, `..` or a name; otherwise the link is refused when used. A command follows at most 8 links. Nothing outside
the store folder may ever be read, changed or created.

`link` and `move` create no folders. `put` creates the folders named in PATH that are missing, but a link that
leads to nothing gives `err missing`. A missing name, or a non-folder in the middle of a path, also gives `err missing`.
A `get` that ends at a folder gives `err missing`.

Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
