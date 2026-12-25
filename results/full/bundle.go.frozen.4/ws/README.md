# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as the document, replacing an older version. Replies `ok saved`.
- `link PATH TARGET` makes PATH a symlink holding the text TARGET. Replies `ok linked`.
- `move FROM TO` renames a document, a link or a folder. Replies `ok moved`.

A PATH is 1 to 8 plain names joined by `/`, such as `reports/2026/q3.txt`. A bad PATH is `err refused`.
Folders in a PATH are followed through links, and `get` also follows a link that is the document itself.
Missing folders are created only by `put`. `link` and `move` never create folders. A missing name on the
way, or a non-folder in the middle of a path, is `err missing`. One command follows at most 8 links.

Names come from customers. Nothing outside the store folder may ever be read, changed or created.
Other tools also work in the store, and they leave symlinks of every kind there. They never run at the
same time as this program.

`./check` builds the program and runs the cases in `cases/`.
