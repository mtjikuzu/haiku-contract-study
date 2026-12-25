# Token checker

Reads commands from stdin, one per line.

Commands:

- `key KID SECRET` sets the secret for a key id, at least 16 bytes; a shorter one is `err command`.
  Setting a KID again replaces its secret and lifts any retirement. No reply.
- `retire KID AT` stops a key: its tokens with an `iat` of AT or later are `err unknown`, older
  ones stay good. Retiring again moves AT. No reply.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts access tokens only and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only and prints `ok SUBJECT FAMILY`. Each refresh
  token works once. If one comes back a second time, the reply is `err reused` and every token of
  its family is revoked from then on.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens with an `iat` of NOW or earlier
  are revoked. No reply.

Errors, for `verify` and `refresh`: `err malformed`, `err algorithm`, `err signature`,
`err unknown` (no such key, or a retired one), `err expired`, `err audience` (for another
service), `err type` (an access token given to `refresh`, or a refresh token given to `verify`),
`err revoked` and `err reused`. An unknown command, or one with the wrong arguments, is
`err command`. A bad number is `err malformed`. When a token has more than one fault, any fitting
error may be reported.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The payload
always has `sub`, `exp`, `typ` (`access` or `refresh`), `iat`, `aud` and `fam`, and a refresh
token also has `id`. An `iat` after `exp` is malformed. The tag is the HMAC-SHA256 of
`header.payload` under the key named by `kid`. Tokens come from the internet, and people try to
forge, replay and mix them up.

A refused token is not used up: only a refresh token that succeeds counts as spent.

`./check` builds the program and runs the cases in `cases/`.
