# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` and `leave GROUP MEMBER` add and remove
  a user or group member. A member counts only while it has the same tenant as the group, and
  membership is transitive through groups. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM act on DOC for TO (a user or group of
  any tenant) until UNTIL. `write` includes reading. TO gets only what FROM can do at the time of
  the question. Reusing an ID replaces the older delegation; `revoke ID` ends it. No reply.
- `suspend USER` and `resume USER`: while suspended, a user's sessions are denied and the
  handovers they made do not count. Defining the user again does not lift a suspension. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES. A delegation is
over once NOW reaches UNTIL.

`./check` builds the program and runs the cases in `cases/`.
