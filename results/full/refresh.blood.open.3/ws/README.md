# Token checker

Reads commands from stdin, one per line. Each reply is one line.

- `key KID SECRET` sets the signing key `KID`, with a secret of at least 16 bytes. Setting a KID
  again replaces its secret and lifts its retirement. No reply. A short secret is `err command`.
- `retire KID AT` stops a key. Its tokens with an `iat` of AT or later are `err unknown`; older
  ones stay good. Retiring again moves AT. No reply, or `err unknown` if there is no such key.
- `service NAME` says which service this is. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens with an `iat` of NOW or earlier
  are `err revoked`. A later logout moves the cut-off on, but an earlier one never moves it back.
  No reply.
- `verify NOW TOKEN` accepts access tokens only. It prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only. It prints `ok SUBJECT FAMILY`. Each refresh
  token works once. If a token whose `id` was already used in its family comes back, it is
  `err reused`, and from then on every token of that family is `err revoked`.

Errors are `err malformed`, `err algorithm`, `err signature`, `err expired`, `err unknown`,
`err type`, `err audience`, `err revoked`, `err reused`, or `err command` for a line that is not a
command. A refused token is not used up. If a token has more than one fault, the checker reports
one of them.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The tag is the
HMAC-SHA256 of `header.payload`, under the key named by `kid`.

- Header: `alg` must be `HS256`, and `kid` names the key.
- Payload: `sub` is the subject, `exp` the expiry, `iat` the issue time (never after `exp`),
  `typ` is `access` or `refresh`, `aud` the service it is for, and `fam` the login it belongs to.
  Refresh tokens also have `id`. A missing field is `err malformed`.
- A token expires when NOW reaches `exp`.

Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
