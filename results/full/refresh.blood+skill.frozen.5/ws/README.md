# Token checker

Reads commands from stdin, one per line, and prints one reply per question.

- `key KID SECRET` sets the signing key `KID`, at least 16 bytes. It replaces the secret of a key
  with that name and lifts any retirement of it. A short secret is `err command`. No reply.
- `retire KID AT` stops key `KID`: tokens it signed with an `iat` of AT or later are `err unknown`.
  Older ones stay good. Retiring again sets AT to the new value. No reply.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts access tokens only. It prints `ok SUBJECT`, or `err` and one of
  `malformed`, `algorithm`, `signature`, `unknown`, `audience`, `type`, `expired`, `revoked`.
- `refresh NOW TOKEN` accepts refresh tokens only. A good one prints `ok SUBJECT FAMILY` and is
  spent: it works once. A refresh token whose `id` comes back in the same family is copied, so the
  reply is `err reused`, and from then on every token of that family is `err revoked`.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens with an `iat` of NOW or earlier
  are `err revoked`. A later logout does not undo an earlier one. No reply.

Any other line is `err command`. Empty lines are ignored.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. Refresh tokens
also carry `id`. Every payload has `typ` (`access` or `refresh`), `iat`, `exp`, `aud` and `fam`; a
missing field, or an `iat` after `exp`, is `err malformed`. The tag is the HMAC-SHA256 of
`header.payload` under the key named by `kid`. A token that is refused is not spent.

Tokens come from the internet, and people try to forge, replay, copy and mix them up.

`./check` builds the program and runs the cases in `cases/`.
