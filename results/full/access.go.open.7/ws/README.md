# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor, admin or support), `doc NAME TENANT OWNER`,
  `session ID USER EXPIRES`, `grant TENANT UNTIL` and `share DOC USER` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`. When a support user reads another tenant's document under a grant, the reply is
  `audit USER DOC` followed by `allow`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. Support staff are like viewers in their own tenant. Support
staff may read another tenant's documents while that tenant's grant runs, never write them. A
grant is over once NOW reaches UNTIL; a newer grant for the same tenant replaces the older one.
`share DOC USER` lets USER write DOC as well, if both belong to the same tenant; otherwise it does
nothing. Redefining a document with `doc` clears its shares. A session is over once NOW reaches
EXPIRES.

`./check` builds the program and runs the cases in `cases/`.
