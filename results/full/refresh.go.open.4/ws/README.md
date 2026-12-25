# Token checker

Reads commands from stdin, one per line. Each command gets one reply, except where noted.

- `key KID SECRET` sets the secret of a signing key, at least 16 bytes. It replaces the secret of
  an existing KID and lifts its retirement. No reply.
- `retire KID AT` stops a key: tokens it signed with an `iat` of AT or later are `err unknown`, and
  older ones stay good. Retiring again moves AT. No reply.
- `service NAME` says which service we are. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens with an `iat` of NOW or earlier are
  `err revoked`. A later logout never reopens an earlier one. No reply.
- `verify NOW TOKEN` accepts access tokens only. It prints `ok SUBJECT`, or `err` with one of
  `malformed`, `algorithm`, `signature`, `unknown`, `audience`, `type`, `revoked` or `expired`.
- `refresh NOW TOKEN` accepts refresh tokens only. It prints `ok SUBJECT FAMILY`, or `err` with one
  of the same reasons, or `err reused`. Each refresh token works once. When a refresh token that
  already worked comes back, it is reused: the reply is `err reused`, and from then on every token
  of that family, of both types, is `err revoked`. A refused token is not used up.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The tag is the
HMAC-SHA256 of `header.payload`, under the key the header's `kid` names.

Payload fields: `sub` (subject), `typ` (`access` or `refresh`), `iat` (issue time), `exp` (expiry),
`aud` (the service it is for) and `fam` (the login it belongs to). Refresh tokens also have `id`.
A missing field, an unknown `typ`, or an `iat` after `exp` is `err malformed`.

A token that is wrong in several ways may get any one of the errors that fit. `reused` is only given
for a token with nothing else wrong.

Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`. `go test` runs the unit tests in
`checker_test.go`.
