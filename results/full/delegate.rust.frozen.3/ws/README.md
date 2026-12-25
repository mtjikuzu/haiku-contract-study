# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT`, `join GROUP MEMBER`, `leave GROUP MEMBER`, `delegate ID FROM TO DOC
  read|write UNTIL`, `revoke ID`, `suspend USER` and `resume USER` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES.

Groups hold users and other groups. A member counts in a group only while it has the group's
tenant, and membership passes through nested groups. A delegation lets FROM hand TO (a user or
a group, of any tenant) access to DOC until UNTIL, and TO gets only what FROM can do at that
moment. A delegation reaches TO only while it is active (NOW before UNTIL). Using an ID again
replaces the earlier delegation. A suspended user's sessions are denied, and nothing they handed
over counts. Names are never both a user and a group, and may be defined after they are used.

`./check` builds the program and runs the cases in `cases/`.
