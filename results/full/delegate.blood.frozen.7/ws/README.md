# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Groups and hand-overs. None of these prints a reply:

- `group NAME TENANT` creates a group. `join GROUP MEMBER` and `leave GROUP MEMBER` add and remove a
  member, which is a user or another group. A member counts only while it has the same tenant as the
  group. Membership is transitive: a member of a group that is itself in a second group is in the second.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand TO (a user or a group, of any tenant)
  access to DOC until UNTIL. `write` also covers reads. Re-using an ID replaces the older delegation.
  `revoke ID` ends one.
- `suspend USER` and `resume USER`. A suspended user has no sessions, and whatever they handed over
  does not count. Defining the user again with `user` does not lift a suspension.

A user may do something if its own role or ownership allows it, or if someone handed it access that
is still active and that the giver may do at that moment. Commands may name users, groups and documents
before they are defined.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES, and so is a
delegation once NOW reaches UNTIL.

`./check` builds the program and runs the cases in `cases/`.
