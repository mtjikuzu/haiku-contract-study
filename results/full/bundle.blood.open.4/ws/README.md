# Document store

Reads commands from stdin, one per line, and prints one reply per command.

A **path** is 1 to 8 names with `/` between them, such as `reports/2026/q3.txt`. A **name** is 1 to 64
bytes of letters, digits, `.`, `_` and `-`, and never starts with a dot. A path that breaks these rules is
`err refused`, before anything else is looked at.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document at PATH, replacing an older version. Prints
  `ok saved`. Folders named in PATH that do not exist are created.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Prints `ok linked`. TARGET is relative to
  the folder the link is in and may use `..`. It does not have to exist yet. An absolute TARGET is refused.
- `move FROM TO` renames a document, a link or a whole folder. Prints `ok moved`.

Links:

- `get`, `put` and `move` follow links for the folders on the way to a name. `get` also follows a link that
  is the document itself. `put`, `link` and `move` take the last name of their path as it is, so they never
  follow a link there: `move` moves the link itself.
- Links that other tools left are followed the same way. Each part of a link's text must be `.`, `..` or a
  name; any other part is `err refused`, when the link is used.
- `..` means the folder that really holds the current one, as in `cd -P`.
- A link that leads out of the store is `err refused`, even if it comes back in.
- One command follows at most 8 links, across all of its paths. Needing more is `err refused`.

Replies:

- `err missing`: something is missing on the way, something that is not a folder is in the middle of a path,
  `get` ends at a folder, a link leads to nothing, or `move`'s FROM is missing.
- `err refused`: a path or link text breaks the rules, a link would leave the store, `link` or `move` finds
  something already at the new name, or a folder would be moved into itself.
- `link` and `move` create no folders.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

The program calls `symlink`, `readlink` and `rename` through the C library (`std.os.Libc`), so
`package.blood` declares FFI with no symbols of its own.

`./check` builds the program and runs the cases in `cases/`.
