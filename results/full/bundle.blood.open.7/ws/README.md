# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document at PATH, replacing an older version. Folders named in
  PATH that do not exist are created. Prints `ok saved`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Prints `ok linked`. PATH must not be taken.
  Folders are not created.
- `move FROM TO` renames a document, a link or a whole folder. Prints `ok moved`. TO must be free. Folders are not
  created, and a folder may not move into itself.

Replies are `err missing`, `err refused`, `err io`, or `err command` for a malformed line.

## Paths

A path is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A name is 1 to 64 bytes of letters, digits,
`.`, `_` and `-`, and never starts with a dot. A path that breaks these rules is `err refused`, checked before
anything else.

## Links

Other tools also work in the store, and they leave symlinks of every kind there. They never run at the same time
as this program. Links are followed in every command, for folders in the path and for the document itself.

- A link's text is relative to the folder the link is in. An absolute text is refused.
- Each part of a link's text is `.`, `..` or a name that follows the naming rules. Any other part is `err refused`
  when the link is used.
- `..` means the real parent folder, as with `cd -P`: the folder that holds the current one once links are
  resolved.
- A link that leads out of the store is `err refused`, even if it would come back in.
- One command follows at most 8 links. Needing more is `err refused`.
- A link that leads to nothing is `err missing`.

`put` and `move` do not replace or follow the last name: `put` refuses a name that is already a folder or a link,
and `move` renames a link itself.

Nothing outside the store folder may ever be read, changed or created.

`./check` builds the program and runs the cases in `cases/`.
