# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Groups and handing over access. None of these prints a reply.

- `group NAME TENANT` creates a group. `join GROUP MEMBER` and `leave GROUP MEMBER` add and remove a
  member, which is a user or another group. A member counts only while it has the same tenant as the
  group. Membership is transitive: a member of a group that is itself a member of another group is
  also a member of that other group.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand TO (a user or a group of any tenant)
  access to DOC until UNTIL. `write` also covers reading. TO can only do what FROM can do at the
  time of the check. That includes FROM's role, ownership, and what others handed to FROM. Reusing an
  ID replaces the older delegation. `revoke ID` ends one.
- `suspend USER` and `resume USER`. While a user is suspended, its sessions get `deny session`, and
  what it has handed over does not count.

Names are defined in any order. A name is never both a user and a group.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES. An `at` is allowed if
there is any way the user may do the action, through its own rights or through delegations. If not,
it is `deny tenant` when the user and the document are in different tenants, and `deny role` otherwise.

`./check` builds the program and runs the cases in `cases/`.
