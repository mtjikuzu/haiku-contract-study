# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or group to it and
  `leave GROUP MEMBER` removes it. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM share DOC with TO (a user or group of
  any tenant) until UNTIL. `revoke ID` ends it. Reusing an ID replaces the older delegation. No reply.
- `suspend USER` and `resume USER` turn a user's sessions off and back on. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES.

Groups and delegations extend this. A group member counts only while it is in the group's tenant,
and membership passes through nested groups. A delegation lets its taker do only what the giver can
do at that moment, by role, by ownership, or through a delegation the giver received. A suspended
user's sessions are denied, and delegations they gave stop counting until they are resumed.

`./check` builds the program and runs the cases in `cases/`.
