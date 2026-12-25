# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor, admin or support), `doc NAME TENANT OWNER`,
  `session ID USER EXPIRES`, `grant TENANT UNTIL` and `share DOC USER` set things up. No reply.
  A newer `grant` for a tenant replaces the older one. `share` does nothing unless USER and DOC
  belong to the same tenant.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`. An allowed support read of another tenant's document is preceded by a line
  `audit USER DOC`.

Every customer is a tenant. Viewers read, editors, the document's owner and users it was shared
with also write, admins do both, all within their own tenant. Support staff are like viewers in
their own tenant. Across tenants, support staff may read (never write) while the tenant's grant
is running. A session or grant is over once NOW reaches its EXPIRES or UNTIL.

`./check` builds the program and runs the cases in `cases/`.
