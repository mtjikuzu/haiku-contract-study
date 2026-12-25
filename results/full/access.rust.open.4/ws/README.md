# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor, admin or support), `doc NAME TENANT OWNER`,
  `session ID USER EXPIRES`, `grant TENANT UNTIL` and `share DOC USER` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`. For a support user reading another tenant's document under a live grant, it
  prints `audit USER DOC` on the line before `allow`.

Every customer is a tenant. Viewers read, editors, the document's owner and users it was shared
with also write, admins do both, all within their own tenant. Support staff are viewers in their
own tenant. Elsewhere they may only read, and only while the tenant's grant is live (NOW below
UNTIL); a newer grant for a tenant replaces the older one. A session is over once NOW reaches
EXPIRES. `share` only takes effect when USER and DOC belong to the same tenant.

`./check` builds the program and runs the cases in `cases/`.
