# Access service

Reads commands from stdin, one per line, and answers each question.

Setup commands print nothing:

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. Defining a user again replaces its tenant and role.
- `group NAME TENANT` creates a group.
- `join GROUP MEMBER` and `leave GROUP MEMBER` add and remove a member, which is a user or
  another group. A member counts only while it has the same tenant as the group. Membership is
  transitive: a member of a group that is itself a member of another group is in both.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM act on DOC for TO (a user or a group
  of any tenant) until UNTIL. `write` also covers reading. Using an ID again replaces the older
  delegation. TO can only do what FROM can do at that moment: by role, by owning the document, or
  through a delegation handed to FROM.
- `revoke ID` ends a delegation.
- `suspend USER` and `resume USER`. While suspended, a user's sessions are denied and the
  delegations the user handed over do not count. Defining the user again does not lift it.

- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`. `allow` means there is any way the user may do it. Otherwise `deny tenant` is
  printed when the user and the document belong to different tenants, and `deny role` when not.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES. A delegation is
over once NOW reaches UNTIL.

Names may be used before they are defined. A name is never both a user and a group.

`./check` builds the program and runs the cases in `cases/`.
