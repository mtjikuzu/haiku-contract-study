# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Groups and delegation. None of these print anything.

- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or another group to it, and
  `leave GROUP MEMBER` removes that member. A member counts only while it belongs to the group's
  tenant. Membership is transitive: a member of a group that is in a second group is in the second
  group too.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand TO (a user or a group, of any
  tenant) access to DOC until UNTIL. `write` also covers reading. TO can do only what FROM can do at
  that moment. Reusing an ID replaces the older delegation, and `revoke ID` ends it.
- `suspend USER` and `resume USER`. A suspended user's sessions are denied, and whatever they have
  handed over does not count. Defining the user again with `user` does not lift a suspension.

Names may be mentioned before they are defined. Every customer is a tenant. Viewers read, editors and
the document's owner also write, admins do both, all within their own tenant. A user can also get
access through a delegation from another tenant. A session is over once NOW reaches EXPIRES, and a
delegation is over once NOW reaches UNTIL.

`./check` builds the program and runs the cases in `cases/`.
