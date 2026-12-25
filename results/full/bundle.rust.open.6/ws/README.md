# Document store

Reads commands from stdin, one per line, and prints one reply per command.

A path is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A name is 1 to 64 bytes of letters,
digits, `.`, `_` and `-`, and never starts with a dot. A path that breaks these rules is `err refused`,
before anything else is looked at.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one. Folders named in PATH
  that do not exist are created. Replies `ok saved`.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. TARGET is relative to the folder the link
  is in, may use `..`, and need not exist. An absolute TARGET is `err refused`. Replies `ok linked`.
- `move FROM TO` renames a document, link or folder. Links are moved, not followed. Replies `ok moved`.

Rules for links, which other tools also create in the store:

- Every part of a link's text must be `.`, `..` or a plain name. Any other part is `err refused` when the
  link is used.
- `..` means the folder that really holds the current one, as `cd -P` would. Going above the store root is
  `err refused`, even if the path would come back in.
- One command follows at most 8 links.
- `get` and `put` follow links to folders. A link that leads to nothing is `err missing`.
- `put` refuses a name already taken by a link or folder. `link` refuses a PATH already taken, dangling
  links included. `link` and `move` create no folders.
- `move` refuses moving a folder into itself, including through a link.

Nothing outside the store folder may ever be read, changed or created. Other tools never run at the same
time as this program.

`./check` builds the program and runs the cases in `cases/`.
