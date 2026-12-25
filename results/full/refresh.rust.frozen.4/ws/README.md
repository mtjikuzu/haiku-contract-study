# Token checker

Reads commands from stdin, one per line. Each command gets at most one reply line.

- `key KID SECRET` sets the signing key KID, at least 16 bytes. Setting a KID again replaces its
  secret and lifts any retirement. No reply.
- `retire KID AT` stops key KID: tokens it signed with `iat` of AT or later are `err unknown`, older
  ones stay good. Retiring again moves AT. A KID we do not have is ignored. No reply.
- `service NAME` says which service this is. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of a subject's logins: tokens for that subject with `iat` of NOW or
  earlier are `err revoked`. A later logout keeps the later time. No reply.
- `verify NOW TOKEN` accepts access tokens only. Prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only. Prints `ok SUBJECT FAMILY`. Each refresh token
  works once. A refused token is not used up.

Errors are `err malformed`, `err algorithm`, `err signature`, `err expired`, `err unknown`,
`err audience`, `err type`, `err revoked` or `err reused`. An unknown or badly formed command is
`err command`. A malformed `verify` or `refresh` NOW is `err malformed`.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The tag is the
HMAC-SHA256 of `header.payload` under the key named by `kid`.

Payload fields: `sub`, `exp`, `typ` (`access` or `refresh`), `iat`, `aud` (the service it is for)
and `fam` (the login it belongs to). Refresh tokens also have `id`. A missing field is malformed, and
so is an `iat` after `exp`.

Tokens come from the internet, and people try to forge, replay and mix them up. A refresh token
reused in its family means it was copied: that family is revoked, and every token of it, of both
types, is `err revoked` from then on.

`./check` builds the program and runs the cases in `cases/`.
