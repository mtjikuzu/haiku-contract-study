# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or another group, and
  `leave GROUP MEMBER` takes it out again. A member counts only while it has the group's tenant;
  membership passes up through groups, and cycles are fine. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand TO (a user or a group, of any
  tenant) access to DOC until UNTIL. TO can only do what FROM can do at that moment. Reusing an
  ID replaces the older one. `revoke ID` ends it. No reply.
- `suspend USER` and `resume USER`. While suspended, a user's sessions are over and whatever they
  handed over does not count. Defining the user again with `user` does not lift it. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES. A delegation is
over once NOW reaches UNTIL. Names may be used before they are defined; everything is worked out
at the time of each `at` question.

`./check` builds the program and runs the cases in `cases/`.
