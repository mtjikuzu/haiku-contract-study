# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older version. Prints `ok saved`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Prints `ok linked`.
- `move FROM TO` renames a document, a link or a folder. Prints `ok moved`.

Any other line gets `err command`. Blank lines get no reply.

## Paths

A path is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A name is 1 to 64 bytes of
letters, digits, `.`, `_` and `-`, and never starts with a dot. A path that breaks these rules
gets `err refused`, before anything else is looked at.

## Links

Other tools leave symlinks of every kind in the store. This program only uses them through the
rules below, and never asks the OS to follow one.

- A link's text is relative to the folder the link is in. It may use `..`. A link whose text is
  absolute, empty, or has any part other than `.`, `..` or a plain name is refused when it is used.
- `..` is the folder that really holds the current one, as `cd -P` would take it. Going above the
  store root is refused, even if a later `..` would come back in.
- One command follows at most 8 links, counted across all its paths. Needing more is `err refused`.
- A link that leads to nothing, or a file where a folder is needed, is `err missing`.
- `link` and `move` create no folders. `put` creates the folders its path names that are missing,
  but never through a link that leads to nothing.
- `get` and `put` follow links to folders on the way. `put` refuses a last name that is already a
  link or a folder, and `link` refuses any name that is taken. `move` takes the last name of each
  path as it is, so moving a link moves the link itself.
- `move` refuses a folder moved into itself. FROM is looked at before TO.

## Layout

- `contract.blood`: the naming rules, path and link-text parsing, and the error kinds.
- `walk.blood`: resolving a path inside the store, following links.
- `ops.blood`: the four commands.
- `main.blood`: the command loop.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store. They never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`. The cases' store is in `cases/store`;
it holds no symlinks, because `blood check` refuses any symlink in the project tree. Cases create
their links with `link`.
