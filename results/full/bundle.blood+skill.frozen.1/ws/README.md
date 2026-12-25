# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as that document, replacing an older one. Replies `ok saved`.
  Folders on the way that do not exist are created.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Replies `ok linked`. Creates no folders.
- `move FROM TO` renames a document, a link or a folder. Replies `ok moved`. Creates no folders.

Errors: `err missing`, `err refused`, `err io`, or `err command` for a malformed line.

## Paths

A path is 1 to 8 names joined by `/`. A name is 1 to 64 bytes of letters, digits, `.`, `_` and `-`,
and it never starts with a dot. Anything else is `err refused`, checked before anything else.

Links are followed for folders anywhere on a path, and for the document itself in `get`. A link's
text is relative to the folder the link is in. Each part of the text must be `.`, `..` or a name
that follows the naming rules; otherwise the link is `err refused` when it is used. `..` means the
folder that really holds the current one (as `cd -P`), so a link that leads out of the store is
`err refused`. One command follows at most 8 links (for `move`, the two paths together).

`put` does not follow a link at the last name: if that name is a link or a folder, the reply is
`err refused`. `move` and `link` also take the last name as it is. Anything missing on the way, or
a file where a folder is needed, is `err missing`.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
