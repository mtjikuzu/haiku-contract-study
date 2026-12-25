# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or another group, and
  `leave GROUP MEMBER` removes it. No reply.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand TO (a user or a group, of any
  tenant) access to DOC until UNTIL. Reusing an ID replaces the older delegation. `revoke ID` ends
  one. No reply.
- `suspend USER` and `resume USER`. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES.

Groups: a member counts only while it has the same tenant as the group. A group that is a member
of another group passes its members on to it, so membership is transitive.

Delegations: TO can only do what FROM can do at that moment, whether through its role, by owning
the document, or through what others handed to FROM. A delegation ends once NOW reaches UNTIL.
Delegations from a suspended user do not count, and a suspended user's sessions are denied.

Commands may come in any order: a name may be used before it is defined. A name is never both a
user and a group.

`./check` builds the program and runs the cases in `cases/`.
