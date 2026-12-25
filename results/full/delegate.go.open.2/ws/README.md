# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Groups and handovers. None of these prints a reply.

- `group NAME TENANT` creates a group. `join GROUP MEMBER` and `leave GROUP MEMBER` add or remove
  a user or group. A member counts only while it shares the group's tenant. Membership is
  transitive: a member of a group that is itself a member of another group is in that one too.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM share access to DOC with TO (a user or
  group, of any tenant) until UNTIL. The delegation only passes on what FROM can do at the time of
  the question. Reusing an ID replaces the old delegation; `revoke ID` ends it.
- `suspend USER` and `resume USER`. While suspended, a user's sessions are denied and whatever
  they handed over does not count.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES. A delegation is
over once NOW reaches UNTIL. An `at` answer is `allow` if any of these gives the user access.
Otherwise it is `deny tenant` when the user and the document differ in tenant, and `deny role`
when they match.

Names, IDs and tenants contain no spaces. A name is never both a user and a group. Commands may
refer to names that are defined later.

`./check` builds the program and runs the cases in `cases/`.
