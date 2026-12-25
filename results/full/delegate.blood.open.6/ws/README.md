# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Customers can share access. None of these print a reply:

- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or another group, and
  `leave GROUP MEMBER` removes it. A member counts only while it belongs to the group's tenant.
  Membership is transitive: a member of a group that is itself a member of another group is part
  of that group too.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand access to TO, a user or a group of
  any tenant, until UNTIL. `write` includes reading. TO gets only what FROM can do at the moment of
  the question, whether by role, by owning DOC, or through delegations handed to FROM. Reusing an ID
  replaces the older delegation, and `revoke ID` ends it.
- `suspend USER` and `resume USER`. A suspended user's sessions are denied, and what they handed
  over does not count. Defining the user again with `user` does not lift a suspension.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES, and a delegation is
over once NOW reaches UNTIL. An answer is `allow` whenever there is any way to do it. Otherwise it is
`deny tenant` if the user and the document belong to different tenants, and `deny role` if not.

Names, IDs and tenants have no spaces. Commands may arrive in any order.

`./check` builds the program and runs the cases in `cases/`.
