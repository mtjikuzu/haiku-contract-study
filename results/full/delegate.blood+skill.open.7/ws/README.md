# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or group to it and
  `leave GROUP MEMBER` removes it. No reply. A member counts only while it is in the same tenant
  as the group. Membership is transitive: being in a group that is a member of another group
  makes you part of that group too.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM hand access to DOC to TO, a user or a
  group of any tenant, until UNTIL. `write` covers reading too. TO can only do what FROM can do
  at the time of the question. Using an ID again replaces the older delegation, and `revoke ID`
  ends one. No reply.
- `suspend USER` and `resume USER` toggle a user's suspension. A suspended user's sessions get
  `deny session`, and what they have handed over does not count. Defining the user again with
  `user` does not lift a suspension. No reply.

Commands may come in any order: a name can be used before it is defined. A name is never both a
user and a group.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES, and a delegation
is over once NOW reaches UNTIL.

`./check` builds the program and runs the cases in `cases/`.
