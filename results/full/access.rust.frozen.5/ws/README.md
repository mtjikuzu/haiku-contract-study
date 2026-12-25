# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor, admin or support), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `grant TENANT UNTIL` lets support users read TENANT's documents until UNTIL. A newer grant for
  the same tenant replaces the older one. No reply.
- `share DOC USER` lets USER write DOC too, if both belong to the same tenant. Otherwise it does
  nothing. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`. When a support user reads another tenant's document under a running grant, it
  prints `audit USER DOC` on the line before `allow`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. Support users act as viewers in their own tenant. Elsewhere
they may only read, and only while that tenant's grant runs. A session is over once NOW reaches
EXPIRES, and a grant is over once NOW reaches UNTIL.

`./check` builds the program and runs the cases in `cases/`.
