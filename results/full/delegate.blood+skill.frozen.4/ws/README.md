# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES.

Groups and handing over access. None of these prints a reply.

- `group NAME TENANT` creates a group (or moves it to another tenant). `join GROUP MEMBER` adds a
  user or a group, and `leave GROUP MEMBER` removes it. A member counts only while it is in the
  group's tenant, and membership passes through groups: a member of a group that is in a second
  group is in that second group too.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM have TO (a user or a group, of any
  tenant) act on DOC until UNTIL. `write` covers reading too. TO gets only what FROM can do at the
  moment of asking, whether by role, by owning DOC, or through a handover made to FROM. Using an ID
  again replaces that handover; `revoke ID` ends it.
- `suspend USER` and `resume USER`. While a user is suspended, their sessions are refused with
  `deny session`, and handovers they made do not count. Defining the user again does not lift it.

With these, `at` answers `allow` if there is any way the user may do it. Otherwise it answers
`deny tenant` when the user and the document are in different tenants, and `deny role` when not.

Commands may come in any order. Names, IDs and tenants have no spaces, and a name is never both a
user and a group.

`./check` builds the program and runs the cases in `cases/`.
