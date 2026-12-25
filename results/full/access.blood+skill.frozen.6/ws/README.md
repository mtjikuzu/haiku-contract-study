# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor, admin or support), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `grant TENANT UNTIL` lets support staff read that tenant's documents until UNTIL. A newer grant
  for the same tenant replaces the older one. No reply.
- `share DOC USER` lets USER write DOC as well, if both belong to the same tenant. Otherwise it
  changes nothing. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`. A support user's allowed read of another tenant's document prints
  `audit USER DOC` on the line just before the `allow`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. Support staff read like viewers in their own tenant, and read
other tenants only under a running grant; they never write another tenant's documents. A session
or grant is over once NOW reaches its end time.

`./check` builds the program and runs the cases in `cases/`.
