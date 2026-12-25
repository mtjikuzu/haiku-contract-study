# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or another group, and
  `leave GROUP MEMBER` removes it. A member counts only while it is in the group's tenant, and
  membership passes through groups nested in groups. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM share DOC with TO (a user or a group,
  of any tenant) until UNTIL. TO can only do what FROM can do at that moment. `write` includes
  reading. Using an ID again replaces the older delegation, and `revoke ID` ends it. No reply.
- `suspend USER` and `resume USER`. While a user is suspended, their sessions are denied and what
  they handed over does not count. Defining the user again does not lift a suspension. No reply.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES. A user may act on
a document if their role, ownership or a delegation allows it. Otherwise the answer is
`deny tenant` when the user and the document are in different tenants, and `deny role` when not.

`./check` builds the program and runs the cases in `cases/`.
