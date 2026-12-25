# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or a group and `leave GROUP
  MEMBER` removes it. A member counts only while it is in the group's tenant, and membership is
  transitive through groups. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM share DOC with TO (a user or a group of
  any tenant) until UNTIL. `write` covers reading too. TO gets no more than FROM can do at that
  moment. Reusing an ID replaces the older delegation; `revoke ID` ends it. No reply.
- `suspend USER` and `resume USER`: while suspended, a user's sessions are denied and what they
  handed over does not count. Defining the user again with `user` does not lift it. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`. It allows if there is any way the user may do it: by role, by owning the document,
  or through a delegation.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES, and a delegation
ends at UNTIL the same way.

`./check` builds the program and runs the cases in `cases/`.
