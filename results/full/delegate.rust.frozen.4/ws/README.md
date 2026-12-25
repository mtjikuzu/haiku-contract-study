# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.
- `group NAME TENANT`, `join GROUP MEMBER` and `leave GROUP MEMBER` manage groups. A member (a user
  or a group) counts only while it is in the group's tenant. Membership is transitive.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand TO (a user or a group, any tenant)
  access to DOC until UNTIL. TO gets only what FROM can do at that moment. Reusing an ID replaces
  it; `revoke ID` ends it.
- `suspend USER` and `resume USER`. A suspended user's sessions get `deny session`, and what they
  handed over does not count.

None of these print a reply. A malformed line prints `err command`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES. A user may also act
through a live delegation from another user, or through a group the delegation names. `allow` means
there is any such way. Otherwise the answer is `deny tenant` if the user and document differ in
tenant, and `deny role` if not.

`./check` builds the program and runs the cases in `cases/`.
