# Token checker

Reads commands from stdin, one per line. State lasts for one run: keys, retirements, logouts and
spent refresh tokens are remembered until the input ends.

- `key KID SECRET` sets the signing key KID, at least 16 bytes. Setting a KID again replaces its
  secret and lifts its retirement. No reply.
- `retire KID AT` stops key KID: its tokens with an `iat` of AT or later are `err unknown`, older
  ones stay good. Retiring again moves AT. No reply.
- `service NAME` says which service this is. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts access tokens only. Prints `ok SUBJECT`, or `err malformed`,
  `err algorithm`, `err unknown`, `err signature`, `err audience`, `err type`, `err expired` or
  `err revoked`.
- `refresh NOW TOKEN` accepts refresh tokens only. Prints `ok SUBJECT FAMILY`, or the same errors.
  Each refresh token works once. Using one a second time prints `err reused` and revokes its whole
  family: from then on every token of that family is `err revoked`.
- `logout NOW SUBJECT` revokes the tokens of SUBJECT with an `iat` of NOW or earlier. No reply.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The header names
the key. The payload has `sub`, `typ` (`access` or `refresh`), `iat`, `exp`, `aud` and `fam`; refresh
tokens also have `id`. A missing field, or an `iat` after `exp`, is `err malformed`. The tag is the
HMAC-SHA256 of `header.payload`. Tokens come from the internet, and people try to forge, replay and
mix them up.

`./check` builds the program and runs the cases in `cases/`.
