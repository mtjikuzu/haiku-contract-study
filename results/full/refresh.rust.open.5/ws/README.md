# Token checker

Reads commands from stdin, one per line. Each command gets one reply, except where noted.

- `key KID SECRET` sets the secret of key `KID`, at least 16 bytes. Setting a KID again replaces its
  secret and lifts any retirement. No reply.
- `retire KID AT` stops key `KID`: its tokens with an `iat` of `AT` or later are `err unknown`, and
  older ones stay good. Retiring again moves `AT`. No reply.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens, of both types, with an `iat` of
  `NOW` or earlier are `err revoked`. A later logout never undoes an earlier one. No reply.
- `verify NOW TOKEN` accepts only access tokens. It prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts only refresh tokens. It prints `ok SUBJECT FAMILY`. Each refresh token
  works once. If the same `id` in the same family comes back, someone has copied it: the reply is
  `err reused`, and from then on every token of that family is `err revoked`.

A refused token is not used up. A token that is not refused by anything else gets `err reused` in
preference to other errors. Otherwise, any error that fits may be reported.

Errors: `err malformed`, `err algorithm`, `err unknown` (no such key, or retired for this `iat`),
`err signature`, `err expired` (`NOW` reached `exp`), `err type`, `err audience`, `err revoked`,
`err reused`. A bad command is `err command`.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The header needs
`alg` and `kid`. The payload needs `sub`, `exp`, `typ` (`access` or `refresh`), `iat`, `aud` and
`fam`. A refresh token also needs `id`. A token whose `iat` is after its `exp` is malformed. The tag
is the HMAC-SHA256 of `header.payload` under the key named by `kid`. Tokens come from the internet,
and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
