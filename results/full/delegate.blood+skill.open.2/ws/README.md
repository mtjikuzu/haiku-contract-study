# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` and `leave GROUP MEMBER` add and remove a
  member, which is a user or another group. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand TO (a user or a group) access to DOC
  until UNTIL. `revoke ID` ends it. Using an ID again replaces the older one. No reply.
- `suspend USER` and `resume USER`. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES.

Groups and delegations:
- A member counts in a group only while it has the group's tenant. Membership is transitive: a user
  in a group that is a member of another group is in that group too.
- A delegation ends once NOW reaches UNTIL. `write` also covers reading.
- A delegation grants TO only what FROM can do at the time of the question, whether by role,
  ownership, or through its own incoming delegations. Changes to FROM take effect immediately.
- A suspended user has no sessions, and the delegations they hand out do not count.
- `allow` if there is any way to do it. Otherwise `deny tenant` if the user and the document are in
  different tenants, and `deny role` if not.

`./check` builds the program and runs the cases in `cases/`.
