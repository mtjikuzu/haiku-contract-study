# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor, admin or support), `doc NAME TENANT OWNER`,
  `session ID USER EXPIRES`, `grant TENANT UNTIL` and `share DOC USER` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`. When a support user reads another tenant's document under a running grant, a
  line `audit USER DOC` comes just before the `allow`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. Documents shared with a user (`share`) are writable by that user
when both belong to the same tenant. Support staff are like viewers in their own tenant. In other
tenants they may only read, and only while that tenant's grant runs. A grant is over once NOW
reaches UNTIL, and a newer grant for the same tenant replaces the older one. A session is over once
NOW reaches EXPIRES.

`./check` builds the program and runs the cases in `cases/`.
