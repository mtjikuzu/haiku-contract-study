# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

The commands below print nothing and may come in any order, so a name can be used before it is
defined:

- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or another group to it and
  `leave GROUP MEMBER` removes it again. A member counts only while it has the group's tenant, and
  membership is transitive: a member of a group that is itself in a second group is in that group too.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM act on DOC for TO (a user or a group of
  any tenant) until UNTIL, which ends the way a session does. `write` covers reading too. Using an
  ID again replaces that delegation; `revoke ID` ends it. TO can only do what FROM can do at the
  moment `at` asks: by role, by owning the document, or through delegations handed to FROM.
- `suspend USER` and `resume USER`. A suspended user's sessions get `deny session`, and what they
  handed over does not count. Defining the user again with `user` does not lift a suspension.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES. An `at` that is
allowed by a delegation may cross tenants; otherwise it is `deny tenant` when the user and the
document belong to different tenants, and `deny role` when they share one.

`./check` builds the program and runs the cases in `cases/`.
