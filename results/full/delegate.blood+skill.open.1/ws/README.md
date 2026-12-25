# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Groups and handing over access. None of these prints a reply.

- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or another group to it,
  and `leave GROUP MEMBER` takes it out again. A member counts only while it is in the same tenant
  as the group. Membership is transitive: a member of a group that is itself a member of another
  group is also a member of that other group.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM allow TO (a user or a group, of any
  tenant) to act on DOC until UNTIL, which ends the way sessions do. `write` includes reading.
  TO gets no more than FROM can do at the moment of the question. That includes FROM's role,
  ownership, and what others handed to FROM. Using an ID again replaces the older one.
  `revoke ID` ends it.
- `suspend USER` and `resume USER`. While a user is suspended, their sessions get `deny session`,
  and what they handed over does not count. Defining the user again with `user` does not lift it.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES. `at` allows the
action if any of the above gives the user that right. Otherwise it answers `deny tenant` when the
user and the document are in different tenants, and `deny role` when they are not.

Commands may come in any order. A name may be mentioned before it is defined.

`./check` builds the program and runs the cases in `cases/`.
