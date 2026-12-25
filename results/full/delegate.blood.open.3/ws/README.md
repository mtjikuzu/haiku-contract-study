# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Groups and delegation. None of these prints a reply.

- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or a group to it, and
  `leave GROUP MEMBER` takes it out again. A member counts only while it is in the same tenant as
  the group. Membership is transitive: a member of a group that is itself a member of another
  group is in that group too, with each link checked the same way.
- `delegate ID FROM TO DOC read|write UNTIL` lets the user FROM hand TO (a user or a group of any
  tenant) access to DOC until UNTIL, which ends the way a session does. `write` also covers
  reading. TO can only do what FROM can do at that moment, by role, by owning the document, or
  through what was handed to FROM. Using an ID again replaces the older delegation, and
  `revoke ID` ends it.
- `suspend USER` and `resume USER`. While a user is suspended, their sessions get `deny session`
  and whatever they handed over does not count. Defining the user again with `user` does not lift
  the suspension.

Names can be used before they are defined, so commands may arrive in any order.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A user from another tenant may still act on a document through
a delegation. `allow` is printed if there is any way the user may do the action. Otherwise the
answer is `deny tenant` when the user and the document are in different tenants, and `deny role`
when they are not. A session is over once NOW reaches EXPIRES.

`./check` builds the program and runs the cases in `cases/`.
