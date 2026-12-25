# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Groups and handed-over access. No reply for any of these:

- `group NAME TENANT` creates a group. `join GROUP MEMBER` and `leave GROUP MEMBER` add and remove
  a user or group. A member counts only while it has the same tenant as the group. Membership is
  transitive: a member of a group that is itself a member of another group is in that one too.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand TO (a user or group of any tenant)
  access to DOC until UNTIL. `write` also covers reading. Reusing an ID replaces the old delegation.
  `revoke ID` ends it.
- `suspend USER` and `resume USER`. A suspended user's sessions are `deny session`, and nothing they
  handed over counts. Defining the user again with `user` does not lift a suspension.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A user may do something if their own role or ownership allows
it, or if a live delegation reaches them and its giver can do the same thing now. That check runs
before the tenant check, so a delegation can grant access across tenants. A session is over once
NOW reaches EXPIRES, and a delegation is over once NOW reaches UNTIL.

`./check` builds the program and runs the cases in `cases/`.
