Customers now keep their documents in folders. Please add this:

1. `get` takes a path of up to 4 folders and then the document, such as `get reports/2026/q3.txt`. Old Windows clients send `\` instead of `/`, and some clients put `./` in front of the path. Both should work.
2. A new command, `put PATH TEXT`, saves TEXT followed by a newline as that document, creating missing folders and replacing an older version. It replies `ok saved`.

A path that is not acceptable gets `err refused`.
