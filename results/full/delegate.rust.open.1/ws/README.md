# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or another group and
  `leave GROUP MEMBER` removes it. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM share DOC with TO (a user or a group of
  any tenant) at `read` or `write` until UNTIL. Reusing an ID replaces the older delegation;
  `revoke ID` ends one. No reply.
- `suspend USER` and `resume USER`. A suspended user's sessions are denied, and delegations they
  give out do not count. Redefining the user with `user` does not lift a suspension. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES.

Groups: a member counts only while it has the same tenant as the group, and membership is
transitive (a member of a group that is itself a member of another group is in that one too).

Delegations: TO can only do what FROM can do at that moment, whether by role, by owning the
document, or through what was handed to FROM. A delegation ends once NOW reaches its UNTIL. Each
question is answered `allow` if there is any way the user may do it; otherwise `deny tenant` when
the user and the document belong to different tenants, and `deny role` when they do not.

Commands may refer to names defined later. A name is never both a user and a group.

`./check` builds the program and runs the cases in `cases/`.
