# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Groups and handing over access. None of these print anything:

- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or another group, and
  `leave GROUP MEMBER` removes it. A member counts only while it belongs to the group's tenant.
  Membership is transitive: a member of a group that is itself a member of another group is in both.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand access to DOC to TO, a user or a
  group of any tenant, until UNTIL. `write` covers reading too. TO can do only what FROM can do at
  the time of the question, whether by role, by owning DOC, or through what others handed to FROM.
  Reusing an ID replaces that delegation. `revoke ID` ends it.
- `suspend USER` and `resume USER`. While a user is suspended, their sessions are denied and
  whatever they handed over does not count. Defining the user again with `user` does not lift it.

Commands may come in any order, so a name can be used before it is defined. A name is never both a
user and a group.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. Access handed over with `delegate` can cross tenants. A session
is over once NOW reaches EXPIRES, and a delegation is over once NOW reaches UNTIL.

`./check` builds the program and runs the cases in `cases/`.
