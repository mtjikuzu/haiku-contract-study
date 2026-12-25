# Token checker

Reads commands from stdin, one per line. Commands with no reply print nothing; any line that is not
a valid command prints `err command`.

- `key KID SECRET` sets the secret for a key ID, at least 16 bytes. Setting a KID again replaces its
  secret and lifts any retirement. No reply.
- `retire KID AT` stops a key: tokens it signed with an `iat` of AT or later are `err unknown`, and
  older ones stay good. Retiring again moves AT. No reply.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of a subject's logins: tokens for that subject with an `iat` of NOW
  or earlier are `err revoked`. A later logout moves the time; an earlier one never lowers it. No reply.
- `verify NOW TOKEN` accepts access tokens only and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only and prints `ok SUBJECT FAMILY`. Each refresh token
  works once. If the same `id` in the same family comes back, it prints `err reused`, and from then
  on every token of that family, of both types, is `err revoked`.

Both commands print `err malformed`, `err algorithm`, `err unknown`, `err signature`, `err audience`,
`err type`, `err expired` or `err revoked` when they refuse a token. `err reused` is only for a
refresh token that is otherwise valid; a refused token is not used up.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The tag is the
HMAC-SHA256 of `header.payload` under the key named by `kid`.

Payload fields: `sub` (subject), `exp` (expiry, when NOW reaches it the token is expired), `typ`
(`access` or `refresh`), `iat` (when it was issued), `aud` (the service it is for) and `fam` (the
login it belongs to). Refresh tokens also have `id`. A missing field, or an `iat` after `exp`, is
`err malformed`.

Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
