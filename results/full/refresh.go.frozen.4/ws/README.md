# Token checker

Reads commands from stdin, one per line.

- `key KID SECRET` sets the signing key KID, with a secret of at least 16 bytes. Setting a KID
  again replaces its secret and lifts its retirement. No reply.
- `retire KID AT` stops key KID: tokens it signed with `iat` of AT or later are `err unknown`;
  older ones stay good. Retiring again moves AT. No reply. An unknown KID is `err unknown`.
- `service NAME` says which service the checker speaks for. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts access tokens only and prints `ok SUBJECT`, or `err malformed`,
  `err algorithm`, `err unknown`, `err signature`, `err audience`, `err type`, `err expired` or
  `err revoked`.
- `refresh NOW TOKEN` accepts refresh tokens only and prints `ok SUBJECT FAMILY`, or the same
  errors as `verify`. Each refresh token works once. Presenting a spent one again prints
  `err reused` and revokes its whole family, so every token of that family is `err revoked`
  from then on. A refused token is not spent.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens with `iat` of NOW or earlier are
  `err revoked`. No reply.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. Payloads also
need `typ` (`access` or `refresh`), `iat`, `aud` (the service) and `fam` (the login). Refresh
tokens also need `id`. A token whose `iat` is after its `exp` is malformed. The tag is the
HMAC-SHA256 of `header.payload`, under the key named by `kid`. Tokens come from the internet, and
people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
