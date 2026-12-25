# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or group to it and
  `leave GROUP MEMBER` removes it. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets FROM's delegate TO (a user or group, any tenant)
  act on DOC until UNTIL. Reusing an ID replaces the old delegation; `revoke ID` ends one. No reply.
- `suspend USER` and `resume USER`. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES.

Groups: a member counts only while it is in the same tenant as the group. Members of a group that
is itself a member of another group also count for that group.

Delegations: TO can do only what FROM can do at the moment of the check, whether by role,
ownership, or delegations handed to FROM. A delegation is over once NOW reaches UNTIL. A suspended
user's sessions are denied, and delegations they hand over do not count.

`./check` builds the program and runs the cases in `cases/`.
