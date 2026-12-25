# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older version, and prints `ok saved`.
  Folders named in PATH that do not exist are created.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET, and prints `ok linked`. PATH must not be taken.
- `move FROM TO` renames a document, a link or a folder, and prints `ok moved`.
- A line that is none of these prints `err command`.

A path is 1 to 8 names joined by `/`. A name is 1 to 64 bytes of letters, digits, `.`, `_` and `-`, and
never starts with a dot. A path that breaks these rules is `err refused`, before anything else is looked at.

Links are followed in the folders of a path, and for the document itself in `get`. A link's TARGET is
relative to the folder the link is in. `..` in a link goes to the folder that really holds the current one,
as `cd -P` does. A link whose text has a part other than `.`, `..` or a name, or that is absolute, is
`err refused` when it is used. A link that leads out of the store is `err refused`. One command follows at
most 8 links. A link that leads to nothing is `err missing`; `link` and `move` create no folders.

Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program. Nothing outside the store folder may ever be read, changed or created.

`./check` builds the program and runs the cases in `cases/`.
