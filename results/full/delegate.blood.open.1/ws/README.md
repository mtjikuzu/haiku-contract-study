# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or a group to it and
  `leave GROUP MEMBER` removes it. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand TO (a user or a group, of any
  tenant) access to DOC until UNTIL. Reusing an ID replaces the older delegation. `revoke ID` ends
  one. No reply.
- `suspend USER` and `resume USER`. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES.

Groups and delegations extend this:
- A member counts for a group only while it is in the same tenant as the group. Membership is
  transitive: a member of a group that is itself a member of another group is in that group too.
- A delegation lets TO do only what FROM can do at that moment, whether by role, by owning the
  document, or through a delegation handed to FROM. It is live from the moment it is made until
  UNTIL. A write delegation covers reads too.
- While a user is suspended, their sessions are denied and whatever they handed over does not count.
- `allow` if there is any way the user may do the action. Otherwise `deny tenant` when the user and
  the document are in different tenants, and `deny role` when they are not.

`./check` builds the program and runs the cases in `cases/`.
