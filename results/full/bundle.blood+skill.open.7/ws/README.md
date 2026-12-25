# Document store

Reads commands from stdin, one per line, and prints one reply per command.

A path is 1 to 8 names with `/` between them, such as `reports/2026/q3.txt`. A name is 1 to 64 bytes of
letters, digits, `.`, `_` and `-`, and never starts with a dot. A path that breaks these rules is `err refused`,
checked before anything else.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as that document, replacing an older version, and prints `ok saved`.
  Folders named in PATH that do not exist are created.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET, and prints `ok linked`. TARGET is relative to the
  folder the link is in, and may use `..`. An absolute TARGET is `err refused`. It does not have to exist yet.
- `move FROM TO` renames a document, a link or a folder, and prints `ok moved`. The last name of each path is
  taken as it is, so moving a link moves the link itself.

Links are followed on the way to folders, and `get` follows the document's own link too. Each part of a link's
text is `.`, `..` or a plain name; a link with any other part is `err refused` when it is used. `..` climbs the
folder that really holds the current one (as `cd -P` does). Nothing may lead out of the store, so climbing above
the store is `err refused`. One command follows at most 8 links, and needing more is `err refused`.

Reply rules: a missing name on the way, or a file in the middle of a path, is `err missing`. `put` and `link`
refuse a name already taken by a link or a folder (`put` replaces a document). `link` and `move` create no
folders, and a link that leads to nothing is `err missing`. `get` on a folder is `err missing`. `move` looks at
FROM first; moving a folder into itself, or onto something that exists, is `err refused`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
