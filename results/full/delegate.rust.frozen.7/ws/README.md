# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` and `leave GROUP MEMBER` add and remove
  a user or group. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand TO (a user or group, any tenant)
  access to DOC until UNTIL. `revoke ID` ends it. Using an ID again replaces the older one. No reply.
- `suspend USER` and `resume USER`. No reply.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES.

Groups: a member counts only while it has the group's tenant, and membership passes through nested
groups. A delegation gives TO no more than FROM can do at that moment, whether by role, by owning
the document, or by a delegation FROM received. A suspended user's sessions are denied and their
delegations do not count. Commands may come in any order; names are resolved when `at` is asked.
`at` answers `allow` whenever any of these paths allows it.

`./check` builds the program and runs the cases in `cases/`.
