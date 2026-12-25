# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT`, `join GROUP MEMBER` and `leave GROUP MEMBER` manage groups. A member is a
  user or another group, and counts only while it belongs to the group's tenant. Membership is
  transitive through nested groups. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand TO (a user or a group, of any
  tenant) access to DOC until UNTIL. `write` covers reading too. TO gets only what FROM can do at
  that moment. Reusing an ID replaces the older delegation. `revoke ID` ends it. No reply.
- `suspend USER` and `resume USER`: while suspended, a user's sessions are denied and what they
  handed over does not count. Defining the user again with `user` does not lift a suspension. No
  reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A user may also act on a document through a delegation, from
any tenant. A session is over once NOW reaches EXPIRES, and a delegation is over once NOW reaches
UNTIL. Names are never both a user and a group. Commands may refer to names defined later.

`./check` builds the program and runs the cases in `cases/`.
