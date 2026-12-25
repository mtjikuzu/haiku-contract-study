# Token checker

Reads commands from stdin, one per line. Keeps all its state in memory for one run.

- `key KID SECRET` sets the signing key KID, at least 16 bytes. Setting a KID again replaces its
  secret and lifts a retirement. No reply.
- `retire KID AT` stops key KID: tokens it signed with an `iat` of AT or later are `err unknown`,
  and older ones stay good. Retiring again moves AT. No reply. An unknown KID is `err unknown`.
- `service NAME` says which service we are. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts access tokens only. It prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only. It prints `ok SUBJECT FAMILY`. Each refresh token
  works once. If a spent token comes back in the same family, it prints `err reused`, and every
  token of that family (both types) is `err revoked` from then on.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens with an `iat` of NOW or earlier are
  `err revoked`. No reply.

Errors from `verify` and `refresh`: `err malformed`, `err algorithm`, `err unknown`, `err signature`,
`err audience`, `err type`, `err expired`, `err revoked`, and `err reused` (refresh only). `err command`
is a line that is not a command.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The tag is the
HMAC-SHA256 of `header.payload`, under the key named by `kid`.

- Header: `alg` (must be `HS256`) and `kid`.
- Payload: `sub`, `exp`, `iat`, `typ` (`access` or `refresh`), `aud` (the service), `fam` (the login).
  Refresh tokens also have `id`. Each field appears once. A missing or empty field, or an `iat`
  after `exp`, is `err malformed`.

A token that is refused is not used up. Tokens come from the internet, and people try to forge,
replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
