# Token checker

Reads commands from stdin, one per line.

- `key KID SECRET` sets the secret of a signing key, at least 16 bytes. Setting a KID again replaces
  its secret and lifts any retirement. No reply. A bad secret is `err command`.
- `retire KID AT` stops a key: tokens it signed with `iat` at or after AT are `err unknown`. Older
  ones stay good. Retiring again moves AT. No reply.
- `service NAME` says which service this checker is. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of a subject's logins: tokens for that subject with `iat` at or
  before NOW are `err revoked`. No reply. A later logout never moves an earlier cutoff back.
- `verify NOW TOKEN` accepts access tokens only. Prints `ok SUBJECT`, or an error.
- `refresh NOW TOKEN` accepts refresh tokens only. Prints `ok SUBJECT FAMILY`, or an error. Each
  refresh token works once. If the same `id` in the same family comes back, it prints `err reused`,
  and from then on every token of that family, of both types, is `err revoked`.

Errors: `err malformed`, `err algorithm`, `err unknown`, `err signature`, `err audience`, `err type`,
`err expired`, `err revoked`, `err reused`. A refused token is not used up. If several things are
wrong with a token, the first of these that applies is reported, in this order: malformed,
algorithm, unknown, signature, audience, type, expired, revoked, reused.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The header names
the key by `kid`. The payload has `sub`, `exp`, `typ` (`access` or `refresh`), `iat` (when it was
issued), `aud` (the service it is for) and `fam` (the login it belongs to). Refresh tokens also have
`id`. A token whose `iat` is after its `exp` is malformed. The tag is the HMAC-SHA256 of
`header.payload`. Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
