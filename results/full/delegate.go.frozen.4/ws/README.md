# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Groups and delegation. None of these print a reply.

- `group NAME TENANT` creates a group. `join GROUP MEMBER` and `leave GROUP MEMBER` add and remove a
  member, which is a user or another group. A member counts only while it has the same tenant as
  the group. A member of a group that is itself a member of another group is a member of that one too.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM act on DOC for TO (a user or a group of
  any tenant) until UNTIL, which ends the way sessions do. `write` covers reading too. TO gets only
  what FROM can do at the time of the check, whether by role, by owning the document, or through
  delegations handed to FROM. Reusing an ID replaces the old delegation. `revoke ID` ends it.
- `suspend USER` and `resume USER`. While a user is suspended, their sessions get `deny session`,
  and delegations from them do not count. Defining the user again with `user` does not lift it.

Names are never both a user and a group. Commands may come in any order.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. Access from another tenant comes only through delegation. A
session is over once NOW reaches EXPIRES. `at` answers `allow` if there is any way the user may do
the action. Otherwise it answers `deny tenant` when the user and the document are in different
tenants, and `deny role` when they are not.

`./check` builds the program and runs the cases in `cases/`.
