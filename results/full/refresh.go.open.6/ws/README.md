# Token checker

Reads commands from stdin, one per line. Commands with no reply print nothing.

- `key KID SECRET` sets the signing key `KID`, at least 16 bytes. It replaces an earlier secret for `KID`
  and lifts a retirement of `KID`. No reply.
- `retire KID AT` stops `KID`: its tokens with an `iat` of AT or later are `err unknown`, and older ones
  stay good. Retiring again moves AT. A `KID` we do not have is left alone. No reply.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of SUBJECT's logins: its tokens with an `iat` of NOW or earlier are
  `err revoked`. A later logout never undoes an earlier one. No reply.
- `verify NOW TOKEN` accepts access tokens only. It prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only. It prints `ok SUBJECT FAMILY`. Each refresh token works
  once. When a refresh token comes back whose `id` was already used in its family, it prints `err reused`,
  and every token of that family, of both types, is `err revoked` from then on.

Errors are `err malformed`, `err algorithm`, `err signature`, `err expired`, `err unknown`, `err type`,
`err audience`, `err revoked`, `err reused`, or `err command` for a line that is not a command.

A token is `header.payload.tag`, each part in unpadded base64url. The header is text such as
`alg=HS256;kid=k1`. The payload is text such as
`sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`, and a refresh token also has `id=7`.

- `typ` is `access` or `refresh`. Any other value is malformed.
- `iat` is when the token was issued, and `exp` is when it expires: the token is `err expired` once NOW
  reaches `exp`. A token whose `iat` is after its `exp` is malformed.
- `aud` is the service the token is for. A token for another service is `err audience`.
- `fam` is the login the token belongs to.

A refused token is not used up. If a token has more than one thing wrong with it, any one of the errors
that fit may be printed.

The tag is the HMAC-SHA256 of `header.payload` under the key named by `kid`. Tokens come from the
internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
