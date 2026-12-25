# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Groups and delegation (no reply unless noted):

- `group NAME TENANT` creates a group (defining it again sets its tenant and keeps its members).
- `join GROUP MEMBER` and `leave GROUP MEMBER` add or remove a user or group. A member counts only
  while it has the same tenant as the group. Membership is transitive: a member of a group that
  is itself in a second group is in the second group too.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM act on DOC for TO (a user or group of
  any tenant) until UNTIL. `write` covers `read`. TO can only do what FROM can do at the time of
  the question. Reusing an ID replaces the old delegation. `revoke ID` ends it.
- `suspend USER` and `resume USER`. A suspended user's sessions get `deny session`, and what they
  handed over does not count. Defining the user again with `user` does not lift a suspension.

Names may be used before they are defined. A name is never both a user and a group.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. Access through a delegation or group can cross tenants. A
question gets `allow` if any path grants it; otherwise `deny tenant` when the user and the document
are in different tenants, and `deny role` otherwise. A session is over once NOW reaches EXPIRES.

`./check` builds the program and runs the cases in `cases/`.
