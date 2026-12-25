# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

The commands below print nothing (a malformed line prints `err command`).

- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or group to it, and
  `leave GROUP MEMBER` removes it. A member counts only while it has the group's tenant. Membership
  is transitive: a member of a group that belongs to a second group is a member of that one too.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM share DOC with TO (a user or group of
  any tenant) until UNTIL. TO can do only what FROM can do at that moment, whether by role, by
  owning DOC, or through access handed to FROM. Reusing an ID replaces the old delegation.
  `revoke ID` ends one.
- `suspend USER` and `resume USER`. While suspended, a user's sessions are `deny session`, and
  access they handed over does not count. Redefining the user with `user` does not lift it.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. Access handed over with `delegate` may cross tenants. A session
is over once NOW reaches EXPIRES, and a delegation once NOW reaches UNTIL. A name is either a user
or a group, never both.

`./check` builds the program and runs the cases in `cases/`.
