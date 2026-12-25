# Token checker

Reads commands from stdin, one per line. Tokens are short-lived access tokens and longer-lived
refresh tokens.

- `key KID SECRET` sets the signing key `KID`, at least 16 bytes. Setting a KID again replaces its
  secret and lifts any retirement. No reply.
- `retire KID AT` stops key `KID`: tokens it signed with an `iat` of `AT` or later are `err unknown`,
  and older ones stay good. Retiring again moves `AT`. No reply. An unknown KID is `err unknown`.
- `service NAME` says which service the checker is for. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts only access tokens. It prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts only refresh tokens. It prints `ok SUBJECT FAMILY`. Each refresh token
  works once. If the same `id` in the same family comes back, it prints `err reused` and every token
  of that family, of both types, becomes `err revoked`.
- `logout NOW SUBJECT` ends all of a subject's logins: tokens for that subject with an `iat` of `NOW`
  or earlier are `err revoked`. It never moves backwards. No reply.

Errors are `err malformed`, `err algorithm`, `err signature`, `err unknown`, `err expired`,
`err type`, `err audience`, `err revoked`, `err reused`, or `err command` for a command the checker
does not know. If more than one thing is wrong with a token, any one of the errors that fit may be
reported. A refused token is not used up.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1`, and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The header names
its key with `kid`. The payload has `sub`, `exp`, `typ` (`access` or `refresh`), `iat` (when it was
issued), `aud` (the service it is for) and `fam` (the login it belongs to). A refresh token also has
`id`. A missing field, or an `iat` after `exp`, is `err malformed`. The tag is the HMAC-SHA256 of
`header.payload` under the key named by `kid`. Tokens come from the internet, and people try to
forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
