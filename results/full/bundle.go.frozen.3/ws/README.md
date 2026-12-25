# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older version. Folders on the way are created. Replies `ok saved`.
- `link PATH TARGET` makes PATH a symlink holding TARGET, relative to the folder the link is in. Replies `ok linked`. Creates no folders and refuses a taken PATH or an absolute TARGET.
- `move FROM TO` renames a document, a link or a folder. Replies `ok moved`. Creates no folders.

A PATH is 1 to 8 names joined by `/`, each name following the naming rules. Anything else is `err refused`.
Links are followed on the way to every path, and `get` also follows the final link. A command follows at most 8 links.
`..` in a link's text means the folder that really holds the current one (as `cd -P`). A link that leads out of the store is `err refused`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
