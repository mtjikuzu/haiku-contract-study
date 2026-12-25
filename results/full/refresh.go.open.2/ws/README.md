# Token checker

Reads commands from stdin, one per line. Each command gets one reply, except where noted.

- `key KID SECRET` sets the signing key named KID, at least 16 bytes. It replaces any earlier secret
  for KID and lifts a retirement of KID. No reply.
- `retire KID AT` stops key KID: tokens it signed with `iat` of AT or later are `err unknown`, and
  older ones stay good. Retiring again moves AT. No reply. For a key we do not have it prints
  `err unknown` (our choice; the spec does not say).
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of SUBJECT's logins: its tokens, of both types, with `iat` of NOW or
  earlier are `err revoked`. A later logout never lifts an earlier one. No reply.
- `verify NOW TOKEN` accepts only access tokens. It prints `ok SUBJECT`, or `err` with one of
  `malformed`, `algorithm`, `unknown`, `signature`, `audience`, `expired`, `type` or `revoked`.
- `refresh NOW TOKEN` accepts only refresh tokens, and spends them. It prints `ok SUBJECT FAMILY`, or
  `err` with one of `malformed`, `algorithm`, `unknown`, `signature`, `audience`, `expired`, `type`,
  `revoked` or `reused`. Each refresh token works once. If a token whose `id` was already spent comes
  back in the same family (and is otherwise fine), it prints `err reused`, and from then on every token
  of that family is `err revoked`.

Any other line prints `err command`.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such as
`alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The tag is the
HMAC-SHA256 of `header.payload`, under the key named by `kid`.

- The header has `alg` and `kid`. The payload has `sub`, `exp`, `typ` (`access` or `refresh`), `iat`,
  `aud` and `fam`. A refresh token also has `id`. A missing field, or `iat` after `exp`, is
  `err malformed`.
- `aud` must equal the service name, or the token is `err audience`.
- A token is `err expired` when NOW reaches `exp`.
- A refused token is not spent. Only a `refresh` that succeeds spends its token.

If more than one thing is wrong with a token, any one of the errors that fit may be reported.

Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
