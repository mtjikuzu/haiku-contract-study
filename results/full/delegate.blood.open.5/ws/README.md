# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Groups, delegation and suspension. None of these print anything:

- `group NAME TENANT` creates a group. `join GROUP MEMBER` and `leave GROUP MEMBER` add and remove a
  user or group. A member counts only while it is in the same tenant as the group, and membership
  passes through nested groups.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM share DOC with TO (a user or group of any
  tenant) until UNTIL. TO gets only what FROM can do at that moment. Reusing an ID replaces it;
  `revoke ID` ends it.
- `suspend USER` and `resume USER`. A suspended user's sessions are denied, and delegations from
  that user do not count.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A user may act on a document of another tenant only through a
delegation. A session is over once NOW reaches EXPIRES, and a delegation ends the same way.

`./check` builds the program and runs the cases in `cases/`.
