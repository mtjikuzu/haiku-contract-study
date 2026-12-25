# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or another group and
  `leave GROUP MEMBER` removes it again. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand TO (a user or a group, of any
  tenant) act on DOC until UNTIL. `write` covers reading too. Using an ID again replaces the older
  delegation; `revoke ID` ends it. No reply.
- `suspend USER` and `resume USER`. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES.

Groups: a member counts for a group only while it belongs to the same tenant as the group. Being
in a group that is itself a member of another group makes you part of that group too.

Delegation: TO can only do what FROM can do at that moment, whether by role, by owning the
document, or through what was handed to FROM. Delegations from a suspended user do not count, and
a delegation ends the way a session does. Anything that changes upstream (a leave, a revoke, an
expiry, a suspension) takes effect at once.

A suspended user's sessions are always `deny session`. Defining the user again with `user` does
not lift a suspension.

`./check` builds the program and runs the cases in `cases/`.
