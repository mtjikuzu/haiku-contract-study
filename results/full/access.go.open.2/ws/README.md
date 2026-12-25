# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor, admin or support), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. Defining a doc again starts it with no shares. No reply.
- `grant TENANT UNTIL` lets support staff read that tenant's documents until UNTIL. A newer grant
  for the same tenant replaces the older one. No reply.
- `share DOC USER` lets USER write DOC too, if both belong to the same tenant. Otherwise nothing
  changes. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`. When support staff read another tenant's document under a running grant, an
  `audit USER DOC` line comes just before the `allow`.

Every customer is a tenant. Viewers read, editors, the document's owner and users it was shared
with also write, admins do both, all within their own tenant. Support staff in their own tenant
are like viewers. Support staff reach other tenants only to read, and only under a running grant.
A session or grant is over once NOW reaches EXPIRES or UNTIL.

`./check` builds the program and runs the cases in `cases/`.
