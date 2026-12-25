# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one. Replies `ok saved`.
  Folders named in PATH that do not exist are created.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Replies `ok linked`. TARGET is relative
  to the folder the link is in (it may use `..`) and need not exist yet. An absolute TARGET is refused.
- `move FROM TO` renames a document, a link or a folder. Replies `ok moved`.
- An unknown or malformed command replies `err command`.

A PATH is 1 to 8 names joined by `/`. A name is letters, digits, `.`, `_` and `-`, 1 to 64 bytes, and does
not start with a dot. Any other path is `err refused`, checked before anything else.

Paths are walked one real folder at a time. Symlinks are followed, and their text must be made of `.`, `..`
and names. A link that leads out of the store is `err refused`, and one command follows at most 8 links.
`..` means the real parent folder, as with `cd -P`. A link that leads to nothing is `err missing`.
`link` and `move` create no folders. `put` refuses a PATH whose last name is already a link or a folder.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
