# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or another group, and
  `leave GROUP MEMBER` removes it. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand TO (a user or a group, of any
  tenant) access to DOC until UNTIL. `write` also covers reading. Using an ID again replaces the
  older one, and `revoke ID` ends it. No reply.
- `suspend USER` and `resume USER`. No reply.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES.

Groups hold users and groups of their own tenant, and membership passes through groups. A user
can also get access through a delegation. A delegation gives TO only what FROM can do at the time
of the check, so a revoked or expired delegation also cuts off everything handed on from it. A
suspended user's sessions are denied, and nothing they handed over counts. `user` does not lift a
suspension.

A command may name a user, group or document that is defined later. `at` answers `allow` if any
of these gives access; otherwise it answers `deny tenant` when the user and the document are in
different tenants, and `deny role` when they are not.

`./check` builds the program and runs the cases in `cases/`.
