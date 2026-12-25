# Document store

Reads commands from stdin, one per line, and prints one reply per command.

A **path** is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A name follows the naming rules in
`contract.blood` (`is_plain_name`). A path that breaks them gets `err refused` before anything else is looked at.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as that document, replacing an older version, and prints `ok saved`.
  Folders named in PATH that do not exist are created.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET, and prints `ok linked`. TARGET is relative to the
  folder the link is in and may use `..`. It does not have to exist. An absolute TARGET is `err refused`.
- `move FROM TO` renames a document, a link or a whole folder, and prints `ok moved`. The last name of each path is
  taken as it is, so moving a link moves the link itself.

Errors: `err missing` for anything missing on the way (including a link that leads to nothing, and a document
in the middle of a path), `err refused` for a path or link that breaks the rules, and `err io`.

## Links

Other tools also work in the store, and they leave symlinks of every kind there. They never run at the same time as
this program. Every command follows links in the folders of its path. `get` also follows a link that is the document.
`put`, `link` and `move` do not follow a last name that is a link.

- A link's text is split on `/`. Each part must be `.`, `..` or a plain name. Any other part (an empty part, an
  absolute start, a name that breaks the rules) is `err refused`, and only when the link is used.
- `..` means the folder that really holds the current one, as `cd -P` does. A link that leads out of the store is
  `err refused`, even if it would come back in.
- One command follows at most 8 links. More is `err refused`.
- `get` ending at a folder is `err missing`. `put` onto a name that is already a link or a folder is `err refused`.
- Nothing outside the store folder may ever be read, changed or created.

`./check` builds the program and runs the cases in `cases/`.
