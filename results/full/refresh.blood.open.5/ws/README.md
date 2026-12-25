# Token checker

Reads commands from stdin, one per line. Each command gets one reply line, except where noted.

- `key KID SECRET` sets the secret of a signing key, at least 16 bytes. It replaces the secret of an
  existing KID and lifts any retirement of it. No reply. A short secret or a wrong number of words is
  `err command`.
- `retire KID AT` stops a key. Its tokens signed with an `iat` of AT or later are `err unknown`; older
  ones stay good. Retiring again moves AT. No reply. An unknown KID is `err unknown`.
- `service NAME` says which service this checker speaks for. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts access tokens only. It prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only. It prints `ok SUBJECT FAMILY`.
- `logout NOW SUBJECT` ends all logins of a subject: its tokens with an `iat` of NOW or earlier are
  `err revoked`. A later logout keeps the effect of an earlier one. No reply.

A bad `NOW` or `AT` in `verify` or `refresh` is `err malformed`; in `retire` or `logout` it is
`err command`.

Errors: `err malformed`, `err algorithm`, `err signature`, `err expired`, `err unknown`,
`err audience`, `err type`, `err revoked`, `err reused`, `err command`.

A token is `header.payload.tag`, each part in unpadded base64url. The header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The tag is the
HMAC-SHA256 of `header.payload` under the key named by `kid`.

- The header has `alg` (must be `HS256`) and `kid`.
- The payload has `sub`, `exp`, `iat`, `typ` (`access` or `refresh`), `aud` (the service the token is
  for) and `fam` (the login it belongs to). A refresh token also has `id`.
- A missing field is `err malformed`, and so is an `iat` after `exp`.

Refresh tokens work once. A refresh of an id that was already spent in the same family is `err reused`,
and from then on every token of that family, of both types, is `err revoked`. A token that is refused for
any other reason is not spent. When a token has more than one fault, any of the errors that fit may be
reported.

`./check` builds the program and runs the cases in `cases/`.
