# Token checker

Reads commands from stdin, one per line. Each command gets at most one reply line.

- `key KID SECRET` sets the signing key `KID`, replacing its secret if it is already there and lifting
  any retirement. The secret is at least 16 bytes; a shorter one, or a line with the wrong number of
  words, is `err command`. No reply.
- `retire KID AT` stops key `KID`: tokens it signed with an `iat` of `AT` or later are `err unknown`,
  and older ones stay good. Retiring again sets a new `AT`. A key we do not have is `err unknown`.
  No reply.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts access tokens only. It prints `ok SUBJECT`, or one of `err malformed`,
  `err algorithm`, `err signature`, `err unknown`, `err expired`, `err type`, `err audience` or
  `err revoked`.
- `refresh NOW TOKEN` accepts refresh tokens only. It prints `ok SUBJECT FAMILY`, or one of the
  errors above. Each refresh token works once. If a refresh token whose `id` was already used in its
  family comes back, it prints `err reused`, and from then on every token of that family is
  `err revoked`.
- `logout NOW SUBJECT` ends all of a subject's logins: tokens for that subject with an `iat` of `NOW`
  or earlier are `err revoked`. A later logout never lifts an earlier one. No reply.

Anything else is `err command`. Empty lines get no reply.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The tag is the
HMAC-SHA256 of `header.payload` under the key named by `kid`.

- The header needs `alg` and `kid`.
- The payload needs `sub`, `exp`, `typ` (`access` or `refresh`), `iat`, `aud` and `fam`. A refresh
  token also needs `id`. A missing field, a `typ` other than those two, or an `iat` after `exp` is
  `err malformed`.

A token that is refused is not used up. Tokens come from the internet, and people try to forge,
replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
