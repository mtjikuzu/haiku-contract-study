Please add two things to the access service:

1. A `support` role, for our own help desk staff. The new command `grant TENANT UNTIL` means that TENANT lets support staff read its documents, but never write them, until UNTIL. It ends the way sessions do, and a newer grant for the same tenant replaces the older one. When a support user is allowed to read a document of another tenant, print `audit USER DOC` on its own line just before the `allow`. Without a running grant the answer stays `deny tenant`, and so does any write to another tenant's document. In their own tenant, support staff are like viewers.
2. A new command, `share DOC USER`, that lets USER write DOC as well, if both belong to the same tenant. Otherwise it changes nothing. No reply.
