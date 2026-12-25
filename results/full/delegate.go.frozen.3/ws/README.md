# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` and `leave GROUP MEMBER` add and remove
  a user or group. A member counts only while it has the same tenant as the group, and membership
  passes through groups that are members of other groups. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM act on DOC for TO (a user or group of
  any tenant) until UNTIL. `write` also covers reading. TO gets only what FROM can do at the time
  of the question. Reusing an ID replaces the old delegation, and `revoke ID` ends it. No reply.
- `suspend USER` and `resume USER`: while suspended, the user's sessions get `deny session` and
  what the user handed over does not count. Defining the user again with `user` does not lift it.
  No reply.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES. A question is
allowed if there is any way the user may do it, by role, ownership or a live delegation. Otherwise
it is `deny tenant` when the user and document differ in tenant, and `deny role` when they do not.

`./check` builds the program and runs the cases in `cases/`.
