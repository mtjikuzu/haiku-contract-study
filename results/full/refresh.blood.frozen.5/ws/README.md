# Token checker

Reads commands from stdin, one per line. Each command gets one reply, except where noted.

- `key KID SECRET` sets the signing key `KID`, at least 16 bytes, and replaces its secret if it is
  already set. It also lifts any retirement of `KID`. No reply. A short secret is `err command`.
- `retire KID AT` stops key `KID`: tokens it signed with an `iat` of `AT` or later are `err unknown`,
  and older ones stay good. Retiring again moves `AT`. No reply.
- `service NAME` says which service this is. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts an access token and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts a refresh token and prints `ok SUBJECT FAMILY`. Each refresh token works
  once. If a token whose `id` was already used in its family comes back, it gets `err reused`, and
  from then on every token of that family, of both types, is `err revoked`.
- `logout NOW SUBJECT` ends all logins of a subject: its tokens with an `iat` of `NOW` or earlier are
  `err revoked`. No reply.

Errors: `err malformed`, `err algorithm`, `err signature`, `err expired`, `err unknown`, `err type`,
`err audience`, `err revoked`, `err reused`. A number that is not a number, such as `NOW` or `AT`, is
`err malformed`. A line that is not a command is `err command`. When a
token has more than one fault, any error that fits may be reported. A refused token is not used up.

A token is `header.payload.tag`, each part in unpadded base64url. The header is text such as
`alg=HS256;kid=k1`. The payload is text such as
`sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. Refresh tokens also have `id`. The tag is the
HMAC-SHA256 of `header.payload` under the key named by `kid`. Every payload needs `sub`, `exp`, `typ`
(`access` or `refresh`), `iat`, `aud` and `fam`. A token whose `iat` is after its `exp` is malformed.
Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
