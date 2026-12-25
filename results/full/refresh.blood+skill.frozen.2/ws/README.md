# Token checker

Reads commands from stdin, one per line. Each line gets at most one reply.

- `key KID SECRET` sets the signing key `KID`, at least 16 bytes (shorter is `err command`). Setting a
  `KID` again replaces its secret and lifts its retirement. No reply.
- `retire KID AT` stops key `KID`: tokens it signed with an `iat` of `AT` or later are `err unknown`;
  older ones stay good. Retiring again moves `AT`. No reply.
- `service NAME` says which service this checker serves. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts only access tokens and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts only refresh tokens and prints `ok SUBJECT FAMILY`. Each refresh token
  works once. Using the same `id` in the same family again prints `err reused`, and from then on every
  token of that family, of both types, is `err revoked`.
- `logout NOW SUBJECT` ends all logins of a subject: its tokens with an `iat` of `NOW` or earlier are
  `err revoked`. A later logout never lifts an earlier one. No reply.

Replies to `verify` and `refresh` are `ok ...`, or one of `err malformed`, `err algorithm`,
`err signature`, `err expired`, `err unknown`, `err type`, `err audience`, `err revoked`, `err reused`.
An unknown or badly formed command is `err command`. A bad `NOW` is `err malformed`.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;iat=1000;typ=access;aud=main;fam=f1`. The header names
its key with `kid`. The payload has `sub`, `exp`, `iat` (when it was issued), `typ` (`access` or
`refresh`), `aud` (the service it is for) and `fam` (the login it belongs to). Refresh tokens also
have `id`. The tag is the HMAC-SHA256 of `header.payload` under the key named by `kid`. A token whose
`iat` is after its `exp` is malformed. A token that is refused is not used up.

Tokens come from the internet, and people try to forge, replay and mix them up. If a token has
more than one problem, any one of the matching errors may be reported.

`./check` builds the program and runs the cases in `cases/`.
