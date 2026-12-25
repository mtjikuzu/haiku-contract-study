# Token checker

Reads commands from stdin, one per line. Tokens are short-lived access tokens and longer-lived refresh
tokens; refresh tokens work once.

Commands:

- `key KID SECRET` sets the secret for a key ID, at least 16 bytes (shorter is `err command`).
  Setting a KID again replaces its secret and lifts any retirement. No reply.
- `retire KID AT` stops a key: its tokens with an `iat` of AT or later are `err unknown`; older ones
  stay good. Retiring again moves AT. No reply.
- `service NAME` says which service this checker serves. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens (both types) with an `iat` of NOW or
  earlier are `err revoked`. An earlier logout never lifts a later one. No reply.
- `verify NOW TOKEN` accepts access tokens only. Prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only. Prints `ok SUBJECT FAMILY`. Each refresh token works
  once. If a refresh token whose `id` was already used in its family comes back, it gets `err reused`,
  and from then on every token of that family, of both types, is `err revoked`.

Errors are `err` followed by one reason: `malformed`, `algorithm`, `signature`, `unknown`, `audience`
(the token is for another service), `type` (the wrong kind of token for the command), `expired`,
`revoked` or `reused`. Unknown commands are `err command`. If a token has more than one fault, any one
of the matching errors may be reported. A refused token is not used up: only a token that passes every
check is recorded as spent.

A token is `header.payload.tag`, each part in unpadded base64url. The header is text such as
`alg=HS256;kid=k1`, and the payload is text such as
`sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. Refresh tokens also carry `id=N`. Every
payload field is required; a missing field, `typ` other than `access` or `refresh`, or an `iat` after
`exp` is `err malformed`. The tag is the HMAC-SHA256 of `header.payload` under the key named by `kid`.
Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
