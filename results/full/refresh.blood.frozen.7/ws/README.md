# Token checker

Reads commands from stdin, one per line.

- `key KID SECRET` sets the signing key `KID`, at least 16 bytes. It replaces the secret of an
  existing KID and lifts its retirement. No reply. A short secret is `err command`.
- `retire KID AT` stops the key `KID`: tokens it signed with an `iat` of `AT` or later are
  `err unknown`, and older ones stay good. Retiring again moves `AT`. No reply.
- `service NAME` says which service this is. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all logins of `SUBJECT`: its tokens with an `iat` of `NOW` or earlier
  are `err revoked`. A later logout never lifts an earlier one. No reply.
- `verify NOW TOKEN` accepts only access tokens. It prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts only refresh tokens. It prints `ok SUBJECT FAMILY`. Each refresh
  token works once. If a refresh token comes back with the same `id` in the same family, it prints
  `err reused`, and from then on every token of that family is `err revoked`.

A refused token is `err` followed by one of `malformed`, `algorithm`, `signature`, `expired`,
`unknown`, `audience`, `type`, `revoked` or `reused`. A refused token changes nothing. An unknown or
badly formed command is `err command`.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;iat=1000;typ=access;aud=main;fam=f1`. The header names
its key by `kid`. The payload has `sub`, `exp`, `iat` (issued at), `typ` (`access` or `refresh`),
`aud` (the service it is for) and `fam` (the login it belongs to). A refresh token also has `id`.
A missing field, or an `iat` after `exp`, is `err malformed`. The tag is the HMAC-SHA256 of
`header.payload`. Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
