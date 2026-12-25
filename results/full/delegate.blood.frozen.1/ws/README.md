# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

These print nothing:

- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or another group, and
  `leave GROUP MEMBER` removes it. A member counts only while it is in the group's tenant. Membership
  is transitive: a group inside a group that counts also gives its members the outer group.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM share DOC with TO, a user or a group of
  any tenant, until UNTIL. `write` also covers reading. TO can only do what FROM can do at the time
  of the check. Reusing an ID replaces that delegation, and `revoke ID` ends it.
- `suspend USER` and `resume USER`. While a user is suspended their sessions are denied, and
  delegations they gave do not count. Defining the user again with `user` does not lift a suspension.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A user can also act on a document through a live delegation or a
group, from any tenant. A session is over once NOW reaches EXPIRES, and a delegation is over once NOW
reaches UNTIL. Names are never both a user and a group, and commands may name things defined later.

`./check` builds the program and runs the cases in `cases/`.
