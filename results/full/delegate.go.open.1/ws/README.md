# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or another group and
  `leave GROUP MEMBER` removes it. No reply. A member counts only while it has the same tenant as
  the group. Membership is transitive: a member of a group is also a member of the groups that
  contain it.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM act on DOC until UNTIL. TO is a user
  or a group of any tenant. Only what FROM can do at the moment of the question is handed on.
  Reusing an ID replaces the older delegation. `revoke ID` ends one. No reply.
- `suspend USER` and `resume USER`. A suspended user's sessions are over, and delegations they
  made do not count. Defining the user again with `user` does not lift a suspension. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Commands may come in any order. A name may be used before it is defined, and only counts once it
is.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A user may also act on a document through a live delegation
from someone who may act on it at that moment. A session is over once NOW reaches EXPIRES, and a
delegation is over once NOW reaches UNTIL.

`./check` builds the program and runs the cases in `cases/`.
