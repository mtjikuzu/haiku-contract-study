# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Groups and hand-overs. None of these print anything.

- `group NAME TENANT` creates a group. `join GROUP MEMBER` and `leave GROUP MEMBER` add and remove
  a user or group. A member counts only while its tenant is the group's tenant. Membership is
  transitive: a member of a group that is itself a member of another group is in that group too.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand DOC to TO (a user or a group of any
  tenant) until UNTIL. `write` covers reading too. TO gets only what FROM can do at the moment
  asked, by role, ownership or what others handed to FROM. Reusing an ID replaces the older one.
  `revoke ID` ends it.
- `suspend USER` and `resume USER`. While suspended, a user's sessions give `deny session` and
  what they handed over does not count. Defining the user again with `user` does not lift it.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES. A user may act
through a delegation even across tenants; `deny tenant` is given only when no way exists and the
user and the document belong to different tenants.

`./check` builds the program and runs the cases in `cases/`.
