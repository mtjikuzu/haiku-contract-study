# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Groups and handed-over access. None of these prints a reply.

- `group NAME TENANT` creates a group. `join GROUP MEMBER` and `leave GROUP MEMBER` add and remove
  a member, which is a user or another group. A member counts only while it has the same tenant as
  the group. Membership is transitive through nested groups.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand access to TO, a user or a group of
  any tenant, until UNTIL. A delegation gives TO only what FROM can do at the moment of the `at`
  question, whether by role, by owning the document, or through what others handed to FROM. Using
  an ID again replaces the older delegation. `revoke ID` ends one.
- `suspend USER` and `resume USER`. While a user is suspended, their sessions get `deny session`,
  and whatever they handed over does not count. Defining the user again with `user` does not lift
  a suspension.

Names are either users or groups, never both. Commands may mention names defined later.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. Access from another tenant comes only through a delegation. A
session is over once NOW reaches EXPIRES, and a delegation ends at UNTIL in the same way.

`./check` builds the program and runs the cases in `cases/`.
