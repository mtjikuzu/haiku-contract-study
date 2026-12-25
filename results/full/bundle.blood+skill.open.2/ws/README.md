# Document store

Reads commands from stdin, one per line, and prints one reply per command.

A PATH is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A name is 1 to 64 bytes of letters,
digits, `.`, `_` and `-`, and never starts with a dot. A PATH that breaks these rules gets `err refused`
before anything else is looked at.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older one, and prints `ok saved`.
  Folders named in PATH that do not exist are created. A link or folder already called PATH's last name gives
  `err refused`.
- `link PATH TARGET` makes PATH a symbolic link holding TARGET, and prints `ok linked`. TARGET is relative to
  the folder the link is in and may use `..`. An absolute TARGET gives `err refused`. PATH must not exist yet,
  and `link` creates no folders.
- `move FROM TO` renames a document, a link or a folder, and prints `ok moved`. A folder can't be moved into
  itself. Something already at TO gives `err refused`. A missing FROM gives `err missing`.

Links are followed on the way through a PATH (and by `get`, for the document itself), so a folder may be a
link. Each part of a link's text must be `.`, `..` or a name; any other part gives `err refused` when the link
is used. `..` is the folder that really holds the current one (as `cd -P` gives), and a link that leads out of
the store gives `err refused`. One command follows at most 8 links in total, and needing a ninth is
`err refused`.

A folder or document that is missing on the way, or a non-folder in the middle of a path, gives `err missing`.
`get` of a folder gives `err missing`. A link that leads to nothing gives `err missing` when it is followed.

Nothing outside the store folder may ever be read, changed or created. Other tools also work in the store and
leave symlinks of every kind there. They never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
