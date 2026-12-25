# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Groups and delegations. None of these print anything:

- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or group to it and `leave
  GROUP MEMBER` removes it. A member counts only while it has the group's tenant. A group that is a
  member of another group makes its members members of that group too.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM act on DOC for TO (a user or a group of
  any tenant) until UNTIL. TO gets only what FROM can do at that moment. Reusing an ID replaces the
  old delegation. `revoke ID` ends one.
- `suspend USER` and `resume USER`. A suspended user's sessions are `deny session`, and nothing they
  delegated counts.

Names may be used before they are defined. Names, IDs and tenants have no spaces.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES. A delegation is over
the same way, once NOW reaches UNTIL.

`./check` builds the program and runs the cases in `cases/`.
