# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor, admin or support), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `grant TENANT UNTIL` lets support staff read TENANT's documents until UNTIL. A newer grant for
  the same tenant replaces the older one. No reply.
- `share DOC USER` lets USER write DOC, if both belong to the same tenant. Otherwise it changes
  nothing. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`. When support staff read another tenant's document under a running grant, it
  prints `audit USER DOC` on the line just before `allow`.

Every customer is a tenant. Viewers read, editors, the document's owner and users it was shared
with also write, admins do both, all within their own tenant. Support staff are like viewers in
their own tenant. Across tenants, support staff may read under a running grant and never write.
A session is over once NOW reaches EXPIRES. A grant is over once NOW reaches UNTIL.

`./check` builds the program and runs the cases in `cases/`.
