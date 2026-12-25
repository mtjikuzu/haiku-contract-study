# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT`, `join GROUP MEMBER` and `leave GROUP MEMBER` manage groups. A member is a
  user or another group. It counts only while it has the group's tenant, and a group inside a
  group passes its members on. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM act on DOC for TO (a user or a group
  of any tenant) until UNTIL. TO gets only what FROM can do at that moment. Reusing an ID replaces
  the older delegation; `revoke ID` ends one. No reply.
- `suspend USER` and `resume USER`. While suspended, the user's sessions are denied and the
  delegations they gave do not count. Redefining the user with `user` does not lift it. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES. A delegation is
over once NOW reaches UNTIL.

`./check` builds the program and runs the cases in `cases/`.
