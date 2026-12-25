We are moving to short-lived access tokens with refresh tokens. Please add this:

1. Several keys. The command becomes `key KID SECRET`, and the token's header names its key, as in `alg=HS256;kid=k1`. A key we do not have is `err unknown`. `retire KID AT` stops a key: tokens it signed with an `iat` of AT or later are `err unknown`, and older ones stay good. Retiring again moves AT. Setting a KID again replaces its secret and lifts the retirement.
2. Every payload now also has `typ` (`access` or `refresh`), `iat` (when it was issued), `aud` (the service it is for) and `fam` (the login it belongs to). Refresh tokens also have `id`. A missing one is `err malformed`. The command `service NAME` says which service we are, and starts as `main`. A token for another service is `err audience`.
3. `verify` only accepts access tokens, and the new command `refresh NOW TOKEN` only accepts refresh tokens. The other type is `err type`. Both types expire when NOW reaches `exp`, as tokens do today.
4. A good refresh prints `ok SUBJECT FAMILY`. Each refresh token works once. If the same `id` in the same family comes back, someone has copied it: reply `err reused`, and from then on every token of that family, of both types, is `err revoked`.
5. `logout NOW SUBJECT` ends all of a subject's logins: tokens for that subject with an `iat` of NOW or earlier are `err revoked`. It has no reply.

If more than one thing is wrong with a token, any one of the errors that fit will do. `err reused` is only for a token with nothing else wrong, and a token that is refused is not used up. A token whose `iat` is after its `exp` is malformed.
