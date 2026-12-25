# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or group to a group and
  `leave GROUP MEMBER` removes it. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand TO (a user or a group) access to
  DOC until UNTIL. `revoke ID` ends it. Reusing an ID replaces the older delegation. No reply.
- `suspend USER` and `resume USER`. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES.

Groups and delegations: a member of a group counts only while it has the group's tenant, and
membership passes through groups that are members of other groups. A delegation lets TO do only
what FROM can do at the time of the question, whether by role, by owning the document, or through
delegations handed to FROM. A delegation is over once NOW reaches its UNTIL. A suspended user's
sessions are denied and delegations from them do not count. A question is `allow` if any route
allows it; otherwise it is `deny tenant` when the user and the document differ in tenant, and
`deny role` when they do not.

`./check` builds the program and runs the cases in `cases/`.
