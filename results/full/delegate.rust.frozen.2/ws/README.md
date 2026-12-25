# Access service

Reads commands from stdin, one per line, and answers each question.

- `user NAME TENANT ROLE` (viewer, editor or admin), `doc NAME TENANT OWNER` and
  `session ID USER EXPIRES` set things up. No reply.
- `group NAME TENANT` creates a group. `join GROUP MEMBER` adds a user or a group to it and
  `leave GROUP MEMBER` removes it again. No reply. A member counts only while it has the same
  tenant as the group; a group inside a group passes its members on.
- `delegate ID FROM TO DOC read|write UNTIL` lets user FROM allow TO (a user or a group of any
  tenant) to act on DOC until UNTIL. `write` covers reading too. TO gets only what FROM can do at
  that moment. Reusing an ID replaces the older delegation; `revoke ID` ends it. No reply.
- `suspend USER` and `resume USER`. While a user is suspended, their sessions are denied and
  whatever they handed over does not count. Defining the user again does not lift it. No reply.
- `at NOW SESSION read|write DOC` prints `allow`, or `deny session`, `deny unknown`, `deny tenant`
  or `deny role`.

Every customer is a tenant. Viewers read, editors and the document's owner also write, admins do
both, all within their own tenant. A session is over once NOW reaches EXPIRES. A delegation is
over once NOW reaches UNTIL. Commands may arrive in any order. A name is never both a user and a
group, and names, IDs and tenants have no spaces.

`./check` builds the program and runs the cases in `cases/`.
