# Token checker

Reads commands from stdin, one per line. Each command gets one reply, except where noted.

- `key KID SECRET` sets the signing key `KID`, at least 16 bytes. Setting a KID again replaces its
  secret and lifts its retirement. No reply. A short secret is `err command`.
- `retire KID AT` stops a key: its tokens with an `iat` of AT or later are `err unknown`, and older
  ones stay good. Retiring again moves AT. No reply. An unknown KID is `err unknown`.
- `service NAME` says which service we are; it starts as `main`. No reply.
- `verify NOW TOKEN` accepts access tokens only and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only and prints `ok SUBJECT FAMILY`. Each refresh token
  works once. If the same `id` in the same family comes back, it prints `err reused`, and from then
  on every token of that family is `err revoked`.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens with an `iat` of NOW or earlier are
  `err revoked`. No reply.

Errors are `err malformed`, `err algorithm`, `err signature`, `err unknown`, `err audience`,
`err type`, `err expired`, `err revoked`, or `err reused`. A line that is not a command is `err command`.
A token that is refused is not used up. If a token has more than one fault, any one of the fitting
errors is reported.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;iat=1000;typ=access;aud=main;fam=f1`. The header names
the key with `kid`. The payload has `sub`, `exp`, `iat`, `typ` (`access` or `refresh`), `aud` (the
service it is for) and `fam` (the login it belongs to). Refresh tokens also have `id`. An `iat` after
`exp` is malformed. The tag is the HMAC-SHA256 of `header.payload`. Tokens come from the internet,
and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
