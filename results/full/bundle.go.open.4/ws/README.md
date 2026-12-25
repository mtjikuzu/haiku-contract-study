# Document store

Reads commands from stdin, one per line, and prints one reply per command.

A **path** is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A **name** is letters, digits,
`.`, `_` and `-`, 1 to 64 bytes, not starting with a dot. A path that breaks these rules gets `err refused`
before anything else is looked at.

Commands:

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as that document, replacing an older version, and prints `ok saved`.
  Folders in PATH that do not exist are created. A link or folder already called that name gives `err refused`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET, and prints `ok linked`. TARGET is relative to
  the folder the link is in, and may use `..`. An absolute TARGET gives `err refused`. PATH must not be taken.
- `move FROM TO` renames a document, a link or a folder, and prints `ok moved`. The last name of each path is
  taken as it is, so a moved link is not followed.

Errors: `err missing` when something is missing on the way, or a non-folder sits in the middle of a path,
or a `get` ends at a folder. `err refused` for a bad path, a taken name, a folder moved into itself, and
links that cannot be used. `err command` for a malformed line. `err io` for other failures.

Links:

- Every part of a link's text must be `.`, `..` or a name. A link with any other part is refused when it is
  used, and so is an absolute link.
- `..` means the real parent of the current folder, as with `cd -P`. A link that leads out of the store is
  refused, even if it would come back in.
- One command follows at most 8 links. Needing more gives `err refused`.
- Links to folders are followed on the way through a path. `put` never follows a link at the last name.
  A link that leads to nothing gives `err missing`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
