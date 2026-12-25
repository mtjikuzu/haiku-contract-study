# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or group to it and
  `leave GROUP MEMBER` removes it again. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand TO (a user or a group, of any
  tenant) access to DOC until UNTIL. `revoke ID` ends it. No reply.
- `suspend USER` and `resume USER`. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES.

Groups: a member counts only while it has the same tenant as the group. A member group passes on
its members to the group it is in, so membership is transitive. Names may be defined after they
are used.

Delegations: a delegation to a user or group lets the recipient do what FROM can do at that
moment, whether by role, by owning the document, or through a delegation handed to FROM. `write`
covers reading. A delegation ends at UNTIL, like a session. Delegations from a suspended user
are ignored, and a suspended user's sessions are denied. Re-using an ID replaces the older
delegation.

`allow` is printed if any of the above permits the action. Otherwise the answer is `deny tenant`
when the user and the document belong to different tenants, and `deny role` otherwise.

`./check` builds the program and runs the cases in `cases/`.
