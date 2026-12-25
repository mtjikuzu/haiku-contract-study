# Document store

Reads commands from stdin, one per line, and prints one reply per command.

A path is 1 to 8 plain names joined by `/`, such as `reports/2026/q3.txt`. A name is letters,
digits, `.`, `_` and `-`, 1 to 64 bytes, and does not start with `.`. A path that breaks these
rules gets `err refused`, before anything else is looked at.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one. Replies
  `ok saved`. Folders named in PATH that do not exist are created.
- `link PATH TARGET` makes PATH a symlink holding the text TARGET. Replies `ok linked`. TARGET is
  relative to the folder the link is in, may use `..`, and need not exist yet. An absolute TARGET is
  refused. `link` creates no folders and refuses a PATH that is already taken.
- `move FROM TO` renames a document, a link or a folder. Replies `ok moved`. Links to folders are
  followed on the way to both, but the last name of each is taken as it is.

Replies that apply to all commands:

- `err missing`: something on the way is missing, or is not a folder in the middle of a path. A
  `get` that ends at a folder is also missing.
- `err refused`: the path breaks the naming rules, a link or folder already has the name, a folder
  would be moved into itself, or a link leads out of the store.
- `err command`: the line is not a command.

Links are followed by `get`, `put`, `link` and `move`, for folders anywhere in the path and, for
`get`, for the document itself. `..` means the folder that really holds the current one, as in
`cd -P`. Each part of a link's text must be `.`, `..` or a plain name, or the link is refused when it
is used. One command follows at most 8 links.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program. All file access goes through `os.Root`, which keeps it inside the store.

`./check` builds the program and runs the cases in `cases/`.
