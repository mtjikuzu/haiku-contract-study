# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or group to it and
  `leave GROUP MEMBER` removes it again. A member counts only while it has the group's tenant, and
  membership is transitive (a group that is a member of another group passes its members on).
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM share DOC with TO (a user or group of any
  tenant) until UNTIL. TO gets only what FROM can do at that moment. `write` includes reading. Reusing
  an ID replaces the old delegation, and `revoke ID` ends it.
- `suspend USER` and `resume USER`. While suspended, a user's sessions are denied and whatever they
  delegated does not count. Defining the user again with `user` does not lift the suspension.

No command prints anything except `at`. Commands may come in any order, and names have no spaces.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. Anyone else may act on a document only through a delegation that
holds. A session is over once NOW reaches EXPIRES, and a delegation is over once NOW reaches UNTIL.

`./check` builds the program and runs the cases in `cases/`.
