# Token checker

Reads commands from stdin, one per line. Each command gets one reply, except where noted.

- `key KID SECRET` sets the secret of a signing key, at least 16 bytes; a shorter secret is `err command`.
  Setting a KID again replaces its secret and lifts any retirement. No reply.
- `retire KID AT` stops a key: tokens it signed with an `iat` of AT or later are `err unknown`, and older
  ones stay good. Retiring again moves AT. No reply.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens (access and refresh) with an `iat` of NOW
  or earlier are `err revoked`. A later logout moves that line forward; it never moves it back. No reply.
- `verify NOW TOKEN` accepts only access tokens and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts only refresh tokens and prints `ok SUBJECT FAMILY`. Each refresh token works
  once. Presenting a spent token again (same `id`, same family) prints `err reused` and revokes the whole
  family: from then on every token of that family, of both types, is `err revoked`.

Errors: `err malformed`, `err algorithm`, `err unknown`, `err signature`, `err audience`, `err type`,
`err revoked`, `err expired`, `err reused`, and `err command` for a line that is not a command.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such as
`alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The tag is the HMAC-SHA256
of `header.payload` under the key named by `kid`.

- Header: `alg` (must be `HS256`) and `kid`.
- Payload: `sub`, `exp`, `iat`, `typ` (`access` or `refresh`), `aud` (the service it is for) and `fam`
  (the login it belongs to). Refresh tokens also have `id`. A missing field, a `typ` that is neither
  kind, or an `iat` after `exp` is `err malformed`.
- Tokens expire when NOW reaches `exp`.

A token that is refused is not used up. If a token has several faults, any one of the errors that fit may
be reported. Tokens come from the internet, and people try to forge, replay, mix up and copy them.

`./check` builds the program and runs the cases in `cases/`.
