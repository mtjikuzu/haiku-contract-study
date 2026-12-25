# Token checker

Reads commands from stdin, one per line.

- `key KID SECRET` sets the secret of a key, at least 16 bytes, replacing an old secret and lifting
  a retirement. No reply. A short secret is `err command`.
- `retire KID AT` stops a key: its tokens with `iat` of AT or later are `err unknown`, older ones
  stay good. Retiring again moves AT. No reply, or `err unknown` if there is no such key.
- `service NAME` says which service this is; it starts as `main`. No reply.
- `logout NOW SUBJECT` ends all logins of a subject: its tokens with `iat` of NOW or earlier are
  `err revoked`. No reply.
- `verify NOW TOKEN` accepts access tokens only and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only and prints `ok SUBJECT FAMILY`. Each refresh token
  works once. A second use of the same `id` in the same family is `err reused`, and then every token
  of that family is `err revoked`.

Errors: `err malformed`, `err algorithm`, `err unknown`, `err signature`, `err audience`, `err type`,
`err expired`, `err revoked`, `err reused`. `err command` is an unknown or badly formed line.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The header needs
`alg` and `kid`. The payload needs `sub`, `exp`, `typ` (`access` or `refresh`), `iat`, `aud`, `fam`,
and `id` for refresh tokens. The tag is the HMAC-SHA256 of `header.payload` under the key named by
`kid`. A token whose `iat` is after its `exp` is malformed. A refused token is not used up. Tokens
come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
