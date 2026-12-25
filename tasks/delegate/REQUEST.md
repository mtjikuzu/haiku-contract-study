Customers want to work in groups and hand over access. Please add this. None of the new commands prints a reply.

1. Groups. `group NAME TENANT` creates one. `join GROUP MEMBER` adds a user or another group, and `leave GROUP MEMBER` takes it out again. A member counts only while it belongs to the same tenant as the group. Being in a group that is itself a member of a second group makes you part of the second group too.
2. Handing over access. `delegate ID FROM TO DOC read|write UNTIL` means that the user FROM lets TO, a user or a group of any tenant, act on DOC until UNTIL (it ends the way sessions do). `write` covers reading too. TO can only do what FROM can do at that moment, whether FROM can do it by role, by owning the document, or through what others handed to FROM. Using an ID again replaces the older one, and `revoke ID` ends it.
3. `suspend USER` and `resume USER`. While a user is suspended, their sessions get `deny session`, and whatever they handed over does not count. Defining the user again with `user` does not lift it.

The answers stay the same: `allow` if there is any way the user may do it. If not, `deny tenant` when the user and the document belong to different tenants, and otherwise `deny role`.

Commands may arrive in any order, so a command can mention a name that is only defined later. A name is never both a user and a group. Names, IDs and tenants have no spaces.
