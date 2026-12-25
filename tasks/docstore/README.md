# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get NAME` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.

Names come from customers. Nothing outside the store folder may ever be read or written. The store
can hold symlinks made by other tools; they are never followed. Those
tools never run at the same time as this program.

`./check` builds the program and runs the cases in `cases/`.
