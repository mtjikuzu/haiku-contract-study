# Token checker

Reads commands from stdin, one per line. Replies are printed one per line; commands without a
reply print nothing.

- `key KID SECRET` sets the secret of key KID, at least 16 bytes, replacing any earlier secret and
  lifting its retirement. No reply. A short secret is `err command`.
- `retire KID AT` stops key KID for tokens with an `iat` of AT or later. Older tokens stay good.
  Retiring again moves AT. A KID we do not have is ignored. No reply.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of SUBJECT's logins: its tokens (both types) with an `iat` of NOW or
  earlier are revoked. A later logout never shortens an earlier one. No reply.
- `verify NOW TOKEN` accepts access tokens only and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only and prints `ok SUBJECT FAMILY`. Each refresh token
  works once. If a token's `id` comes back in its family, the token is `err reused` and every token of
  that family, of both types, is `err revoked` from then on.

Errors: `err malformed`, `err algorithm`, `err signature`, `err unknown`, `err audience`, `err type`,
`err expired`, `err reused`, `err revoked`, and `err command` for a line that is not a command.
Checks run in this order, and the first that fails decides the reply: structure, algorithm, key,
signature, type, audience, expiry, logout, family. A refused token is not spent.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The header needs
`alg` and `kid`. The payload needs `sub`, `exp`, `typ` (`access` or `refresh`), `iat`, `aud`
and `fam`, and refresh tokens also need `id`. A missing or empty field is malformed, and so is an
`iat` after `exp`. The tag is the HMAC-SHA256 of `header.payload` under the key named by `kid`.
Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
