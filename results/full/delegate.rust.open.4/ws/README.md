# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Groups and handed-over access. None of these prints a reply.

- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or a group to it and
  `leave GROUP MEMBER` removes it. A member counts only while it belongs to the same tenant as the
  group. Membership is transitive: a member of a group that is in a second group is in that too.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM share DOC with TO (a user or a group of
  any tenant) at the given level until UNTIL. TO can only do what FROM can do at that moment, by
  role, by owning the document, or through what was handed to FROM. Reusing an ID replaces the
  older delegation. `revoke ID` ends one.
- `suspend USER` and `resume USER`. While suspended, a user's sessions get `deny session` and
  whatever they handed over does not count. Defining the user again with `user` does not lift it.

Commands may arrive in any order; names are looked up when a question is asked.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A user may also act on a document through a live delegation,
even from another tenant. `allow` if there is any such way. Otherwise `deny tenant` when the user
and the document are in different tenants, and `deny role` when they are not. A session is over
once NOW reaches EXPIRES; a delegation is over once NOW reaches UNTIL.

`./check` builds the program and runs the cases in `cases/`.
