# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or another group to it and
  `leave GROUP MEMBER` takes it out again. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM share DOC with TO (a user or a group,
  any tenant) at `read` or `write` until UNTIL. Using an ID again replaces the older one, and
  `revoke ID` ends it. No reply.
- `suspend USER` and `resume USER`. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES.

Access handed over by others is evaluated when asked, so revoking, leaving a group or suspending
someone takes effect at once. A user may do something if any route allows it: their own role or
ownership, or a delegation to them (directly or through a group they belong to). A delegation
gives no more than the delegator has at that moment, and write covers read. A group member counts
only while it has the same tenant as the group, and membership passes through nested groups.
A suspended user's sessions are denied, and delegations they made no longer count.

`./check` builds the program and runs the cases in `cases/`.
