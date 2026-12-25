# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor, admin or support), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `grant TENANT UNTIL` lets support staff of any tenant read TENANT's documents, never write them,
  until UNTIL. A newer grant for the same tenant replaces the older one. No reply.
- `share DOC USER` lets USER write DOC as well, if both belong to the same tenant. Otherwise it
  changes nothing. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`. When a support user is allowed to read another tenant's document under a grant,
  `audit USER DOC` is printed on the line before `allow`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. Support staff are like viewers within their own tenant. A
session or grant is over once NOW reaches its EXPIRES or UNTIL.

`./check` builds the program and runs the cases in `cases/`.
