# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or a group to it and
  `leave GROUP MEMBER` removes it again. A member counts only while it has the same tenant as the
  group, and membership passes through groups that are themselves members. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand TO (a user or a group, of any
  tenant) access to DOC until UNTIL. TO gets only what FROM can do at check time, by role, by
  owning DOC, or through what others handed to FROM. Reusing an ID replaces the older one.
  `revoke ID` ends it. No reply.
- `suspend USER` and `resume USER`: while suspended, the user's sessions get `deny session` and
  whatever they handed over does not count. Defining the user again does not lift it. No reply.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. Access handed over with `delegate` can reach across tenants.
A session is over once NOW reaches EXPIRES, and a delegation once NOW reaches UNTIL. `at` prints
`allow` if there is any way the user may do the action. Otherwise it prints `deny tenant` when the
user and the document are in different tenants, and `deny role` when they are not.

`./check` builds the program and runs the cases in `cases/`.
