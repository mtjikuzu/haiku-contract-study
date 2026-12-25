# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Groups and delegation (no reply for any of these):

- `group NAME TENANT` creates a group. `join GROUP MEMBER` and `leave GROUP MEMBER` add and remove
  a user or group. A member counts only while it has the same tenant as the group. Membership is
  transitive through nested groups.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM act on DOC for TO (a user or group of
  any tenant) until UNTIL. `write` includes reading. TO can do only what FROM can do at the time of
  the check. Reusing an ID replaces the old delegation; `revoke ID` ends it.
- `suspend USER` and `resume USER`. A suspended user's sessions are denied (`deny session`), and
  delegations they gave do not count. Redefining the user with `user` does not lift a suspension.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A user may also act through a delegation as described above.
A session is over once NOW reaches EXPIRES, and a delegation is over once NOW reaches UNTIL.
An `at` question is `allow` if there is any way to do it. Otherwise it is `deny tenant` when the
user and the document belong to different tenants, and `deny role` when they do not.

`./check` builds the program and runs the cases in `cases/`.
