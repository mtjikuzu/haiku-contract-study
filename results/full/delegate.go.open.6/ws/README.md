# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.
- `group NAME TENANT`, `join GROUP MEMBER` and `leave GROUP MEMBER` manage groups. A member is a
  user or a group and counts only while it is in the group's tenant. Membership is transitive.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM act on DOC as TO (a user or group of
  any tenant) until UNTIL, up to what FROM can do then. `revoke ID` ends it. Reusing an ID replaces
  the old delegation.
- `suspend USER` and `resume USER`: a suspended user's sessions get `deny session`, and what they
  handed over does not count.

The commands above print no reply. Malformed commands print `err command`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. Anyone else may do what a delegation allows. A session is over
once NOW reaches EXPIRES, and a delegation once NOW reaches UNTIL.

`./check` builds the program and runs the cases in `cases/`.
