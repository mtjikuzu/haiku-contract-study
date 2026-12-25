# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or a group to it, and
  `leave GROUP MEMBER` removes it. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand access to TO (a user or a group, of
  any tenant) until UNTIL. `write` covers reading. Reusing an ID replaces the old delegation, and
  `revoke ID` ends it. No reply.
- `suspend USER` and `resume USER`. No reply.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES.

- A group member counts only while it has the same tenant as the group. A group inside a group
  passes its members on the same way.
- A user may do whatever they may do on their own, or whatever a delegation from someone who may
  do it hands over. Delegations are checked when `at` runs, so changes take effect at once.
- A suspended user's sessions are over (`deny session`), and what they hand over does not count.
  `user` does not lift a suspension.
- A name is never both a user and a group. Names may be used before they are defined.

`./check` builds the program and runs the cases in `cases/`.
