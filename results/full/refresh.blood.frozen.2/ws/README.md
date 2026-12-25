# Token checker

Reads commands from stdin, one per line. A command with a bad argument, or an unknown command,
prints `err command`. A blank line and commands that have no reply print nothing.

- `key KID SECRET` sets the secret of a signing key, at least 16 bytes. Setting a KID again replaces
  its secret and lifts its retirement. No reply.
- `retire KID AT` stops a key for tokens it signed with an `iat` of AT or later; older ones stay good.
  Retiring again moves AT. No reply.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens with an `iat` of NOW or earlier are
  revoked. A later logout never lifts an earlier one. No reply.
- `verify NOW TOKEN` accepts access tokens and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens and prints `ok SUBJECT FAMILY`. Each refresh token works
  once.

Refusals are `err malformed`, `err algorithm`, `err signature`, `err unknown` (no such key, or a
retired one), `err expired`, `err type` (wrong kind of token), `err audience` (for another service),
`err revoked` and `err reused`. When a token has more than one fault, any of the matching errors may
be printed. A refused token is not used up.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;iat=1000;typ=access;aud=main;fam=f1`. The tag is the
HMAC-SHA256 of `header.payload`, under the key named by `kid`. Every payload has `sub`, `exp`, `iat`,
`typ` (`access` or `refresh`), `aud` (the service) and `fam` (the login). A refresh token also has
`id`. A missing field, or an `iat` after `exp`, is malformed.

A refresh token's `id` is spent by a good refresh. If an `id` comes back within its family, someone
has copied it: the reply is `err reused`, and every token of that family, of both types, is revoked.

Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
