# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or another group to it and
  `leave GROUP MEMBER` removes it again. No reply. A member counts only while it has the same
  tenant as the group holding it. Membership is transitive.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM act on DOC for TO (a user or a group
  of any tenant) until UNTIL. `write` covers reading too. A delegation passes on only what FROM can
  do at the moment of the question. Reusing an ID replaces the older delegation. `revoke ID` ends
  it. No reply.
- `suspend USER` and `resume USER`. A suspended user's sessions are denied, and whatever they
  handed over does not count. Defining the user again with `user` does not lift a suspension. No
  reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. Access can also come from delegations, which may cross tenants.
A session is over once NOW reaches EXPIRES. A delegation is over once NOW reaches UNTIL.

`./check` builds the program and runs the cases in `cases/`.
