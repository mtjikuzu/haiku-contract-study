# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.
- `group NAME TENANT`, `join GROUP MEMBER` and `leave GROUP MEMBER` manage groups. MEMBER is a user
  or a group. A member counts only while it has the same tenant as the group, and membership
  passes through nested groups. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM share DOC with TO (a user or a group of
  any tenant) until UNTIL. TO gets only what FROM can do at that moment. `write` includes reading.
  Reusing an ID replaces the delegation, and `revoke ID` ends it. No reply.
- `suspend USER` and `resume USER`: while suspended, the user's sessions get `deny session` and
  delegations from the user do not count. Defining the user again does not lift a suspension.
  No reply.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES, and a delegation
is over once NOW reaches UNTIL. Access through a delegation is checked when `at` runs, so it
follows whatever is true at that moment. `deny tenant` is given when the user and the document
belong to different tenants and no path allows the action; otherwise `deny role`.

`./check` builds the program and runs the cases in `cases/`.
