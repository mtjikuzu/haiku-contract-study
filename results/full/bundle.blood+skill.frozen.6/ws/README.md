# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as that document, replacing an older version. Replies `ok saved`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Replies `ok linked`.
- `move FROM TO` renames a document, a link or a whole folder. Replies `ok moved`.

A line that is not one of these gets `err command`.

## Paths

A path is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A name is letters, digits, `.`, `_`
and `-`, 1 to 64 bytes, and never starts with a dot. A path that breaks these rules gets `err refused`,
before anything else is looked at.

- `get`, `put`, `link` and `move` follow links to folders on the way to a path. `put` creates folders
  named in its path that do not exist; `link` and `move` never create folders.
- A link is followed only for the folders on the way, and for the document in `get`. In `put`, `link` and
  `move`, the last name is taken as it is: a link there is refused by `put` and `link` and moved as itself by `move`.
- Anything missing on the way, or a non-folder in the middle of a path, is `err missing`. A `get` that
  ends at a folder is `err missing`.
- `put` refuses (`err refused`) a last name that is a folder or a link. `link` refuses a PATH that is
  already taken, and `move` refuses a TO that is already taken or a folder moved into itself.
- `move` looks at FROM first: if nothing is there, the reply is `err missing`.

## Links

- A link's TARGET is relative to the folder the link is in, and may use `..`. An absolute TARGET is
  `err refused`. A TARGET need not exist yet.
- Each part of a link's text must be `.`, `..` or a plain name. A link with any other part is `err refused`
  when it is used.
- `..` means the folder that really holds the current one, as `cd -P` does: a folder reached through a link is
  left to its real parent.
- A link that leads out of the store is `err refused`, even if it would come back in.
- One command follows at most 8 links; needing more is `err refused`. A `move` shares the budget between
  its two paths.

Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`. Nothing outside the store folder may ever be
read, changed or created.
