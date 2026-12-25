# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Groups and hand-over of access. None of these prints anything.

- `group NAME TENANT` creates a group. `join GROUP MEMBER` and `leave GROUP MEMBER` add and remove
  a user or group. A member counts only while it has the group's tenant, and membership is
  transitive through groups.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand TO (a user or group, of any tenant)
  access to DOC until UNTIL. TO can only do what FROM can do at that moment, whether by role,
  ownership, or a grant handed to FROM. Reusing an ID replaces that grant. `revoke ID` ends it.
- `suspend USER` and `resume USER`. A suspended user's sessions are denied, and the grants it
  hands out do not count. Defining the user again does not lift a suspension.

Names are defined in any order: a command may mention a name defined later. Every customer is a
tenant. Viewers read, editors and the document's owner also write, admins do both, all within
their own tenant. Anyone may also act on a document through a grant that reaches them. A session
is over once NOW reaches EXPIRES.

`./check` builds the program and runs the cases in `cases/`.
