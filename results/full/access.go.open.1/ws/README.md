# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor, admin or support), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `grant TENANT UNTIL` lets support staff read that tenant's documents until UNTIL. A newer grant
  for the same tenant replaces the older one. No reply.
- `share DOC USER` lets USER write DOC too, if both belong to the same tenant. Otherwise it changes
  nothing. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`. When a support user reads another tenant's document under a running grant, it
  prints `audit USER DOC` on the line just before `allow`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. Support staff are like viewers in their own tenant. A session
or grant is over once NOW reaches EXPIRES or UNTIL. Writes to another tenant's document are always
denied.

`./check` builds the program and runs the cases in `cases/`.
