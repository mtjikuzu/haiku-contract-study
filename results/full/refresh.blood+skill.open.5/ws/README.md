# Token checker

Reads commands from stdin, one per line, and prints one reply per question.

- `key KID SECRET` sets the signing key `KID`, at least 16 bytes. Setting a KID again replaces its
  secret and lifts its retirement. A short secret is `err command`. No reply.
- `retire KID AT` stops a key: tokens it signed with an `iat` of AT or later are `err unknown`, and
  older ones stay good. Retiring again moves AT. An unknown KID is `err unknown`. No reply.
- `service NAME` says which service we are; it starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of a subject's logins: that subject's tokens (both kinds) with an
  `iat` of NOW or earlier are `err revoked`. A later logout only moves the cutoff forward. No reply.
- `verify NOW TOKEN` accepts access tokens only. It prints `ok SUBJECT`, or an error.
- `refresh NOW TOKEN` accepts refresh tokens only. It prints `ok SUBJECT FAMILY`, or an error. Each
  refresh token works once. Presenting one a second time is `err reused`, and from then on every token
  of that family, of both kinds, is `err revoked`.
- A bad command is `err command`. A bad NOW or AT is `err malformed` for `verify` and `refresh`, and
  `err command` for `logout` and `retire`.

Errors: `err malformed`, `err algorithm`, `err signature`, `err expired`, `err unknown`,
`err audience`, `err type`, `err reused`, `err revoked`. If a token has more than one fault, any
one of the errors that fit may be printed. `err reused` is only given for a token with nothing else
wrong, and a refused token is not used up.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;iat=1000;typ=access;aud=main;fam=f1`. Every payload has
`sub`, `exp`, `iat`, `typ` (`access` or `refresh`), `aud` (the service it is for) and `fam` (the
login it belongs to). Refresh tokens also have `id`. A token whose `iat` is after its `exp` is
malformed. The tag is the HMAC-SHA256 of `header.payload` under the key named by `kid`. Tokens come
from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
