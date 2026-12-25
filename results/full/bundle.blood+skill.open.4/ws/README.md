# Document store

Reads commands from stdin, one per line, and prints one reply per command.

- `root PATH` sets the store folder. No reply.
- `get PATH` prints `ok TEXT` (the document, trimmed), or `err missing`, `err refused` or `err io`.
- `put PATH TEXT` saves TEXT and a newline as that document, replacing an older version. Replies `ok saved`.
  Folders named in PATH that do not exist are created.
- `link PATH TARGET` makes PATH a symlink whose text is TARGET. Replies `ok linked`.
- `move FROM TO` renames a document, a link or a whole folder. Replies `ok moved`.

Any other line, or a command with the wrong number of arguments, prints `err command`.

## Paths

A path is 1 to 8 names joined by `/`, such as `reports/2026/q3.txt`. A name is 1 to 64 bytes of letters,
digits, `.`, `_` and `-`, and never starts with a dot. A path that breaks these rules is `err refused`, and it is
checked before anything else.

A folder in the middle of a path must exist, or be created by `put`. Anything else missing, or a file where a
folder is needed, is `err missing`. `get` on a folder is `err missing`. `link` and `move` never create folders.

## Links

Links are followed for folders anywhere in a path, and for the document itself. A link's text is relative to the
folder that holds the link, and may use `..`. The text is checked when the link is used: each part must be `.`,
`..` or a name that follows the naming rules, otherwise the reply is `err refused`. Absolute text is refused.

- `..` means the real parent of the folder reached so far, as `cd -P` does.
- Leaving the store is `err refused`, even if the path would come back in.
- One command follows at most 8 links. A ninth is `err refused`.
- A link that leads to nothing is `err missing`.

`put` and `move` do not follow a link that is the last name of the path, so `put` onto a link is `err refused`
and `move` moves the link itself. `link` refuses a PATH that is already taken, including by a dangling link.
`move` into a folder itself is `err refused`, and the source is checked first, so a missing source is
`err missing` whatever the target is.

## Safety

Names come from customers. Nothing outside the store folder may ever be read, changed or created. Other tools
also work in the store and leave symlinks of every kind there. They never run at the same time as this program.

## Building and testing

`./check` builds the program and runs the cases in `cases/`. Each case copies `cases/store/` into a temporary
folder and replaces `@ROOT@` in its input with that folder.
