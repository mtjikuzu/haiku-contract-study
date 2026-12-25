# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` and `leave GROUP MEMBER` add and remove a
  member, which may be a user or another group. Neither prints anything.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand TO (a user or group, any tenant)
  access to DOC until UNTIL. `write` includes reading. `revoke ID` ends it. None of these print.
- `suspend USER` and `resume USER` switch a user's access off and on. None of these print.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES.

Membership counts only when the member has the same tenant as the group. A group that is a member
of another group passes its members on, under the same rule.

A delegation gives TO only what FROM can do at that moment, whether by role, by owning the
document, or through something handed to FROM. A delegation ends at UNTIL, just as a session does.
Reusing an ID replaces the older delegation. A suspended user's sessions are denied, and nothing they
handed over counts. Defining the user again with `user` does not lift a suspension.

`at` answers `allow` if there is any way the user may do the action. Otherwise it answers
`deny tenant` when the user and the document are in different tenants, and `deny role` when not.

`./check` builds the program and runs the cases in `cases/`.
