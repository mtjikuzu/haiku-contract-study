# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor, admin or support), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `grant TENANT UNTIL` lets support staff read that tenant's documents until UNTIL. A newer grant
  for the same tenant replaces the older one. No reply.
- `share DOC USER` lets USER write DOC, if both belong to the same tenant. Otherwise nothing
  changes. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`. A support user's allowed read of another tenant's document prints
  `audit USER DOC` on the line before `allow`.

Every customer is a tenant. Viewers read, editors, the document's owner and users it was shared
with also write, admins do both, all within their own tenant. Support staff read like viewers in
their own tenant. Across tenants they may only read, and only while the tenant has a grant. A
session or grant is over once NOW reaches EXPIRES or UNTIL.

`./check` builds the program and runs the cases in `cases/`.
