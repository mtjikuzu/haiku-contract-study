# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.
- `group NAME TENANT`, `join GROUP MEMBER` and `leave GROUP MEMBER` manage groups. A member is a
  user or a group, and counts only while it has the group's tenant. A member of a group that is
  itself a member of another group is a member of that group too. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand access to TO (a user or a group of
  any tenant) until UNTIL. TO can do only what FROM can do at that moment. Reusing an ID replaces
  the older delegation; `revoke ID` ends it. No reply.
- `suspend USER` and `resume USER`: while a user is suspended, their sessions are denied and what
  they handed over does not count. Defining the user again with `user` does not lift it. No reply.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES. Delegations end the
same way: they are active while NOW is before UNTIL. Commands may come in any order.

`./check` builds the program and runs the cases in `cases/`.
