# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor, admin or support), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `grant TENANT UNTIL` lets `support` users read that tenant's documents until UNTIL. No reply.
  A newer grant for the same tenant replaces the older one.
- `share DOC USER` lets USER write DOC as well, if both belong to the same tenant. No reply.
  Otherwise it changes nothing.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`. When a support user reads another tenant's document under a grant, `audit USER DOC`
  is printed on its own line just before the `allow`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. Support staff are like viewers in their own tenant, and may read
(never write) other tenants' documents while a grant for that tenant is in force. A session or grant
is over once NOW reaches EXPIRES or UNTIL. Documents shared with a user can be written by that user.

`./check` builds the program and runs the cases in `cases/`.
