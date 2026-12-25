# Token checker

Reads commands from stdin, one per line. Commands that do not reply print nothing.

- `key KID SECRET` sets the signing secret for `KID`, at least 16 bytes. Setting a KID again
  replaces its secret and lifts any retirement. A short secret is `err command`.
- `retire KID AT` stops the key `KID` for tokens with an `iat` of `AT` or later, which are then
  `err unknown`. Older tokens stay good. Retiring again moves `AT`. An unknown `KID` is `err unknown`.
- `service NAME` says which service this is. It starts as `main`.
- `logout NOW SUBJECT` ends all of a subject's logins: tokens for that subject with an `iat` of
  `NOW` or earlier are `err revoked`. A later logout never lifts an earlier one.
- `verify NOW TOKEN` accepts access tokens only and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only and prints `ok SUBJECT FAMILY`. Each refresh
  token works once. If the same `id` in the same family comes back, it is `err reused`, and every
  token of that family, of both types, is `err revoked` from then on.

Errors for a token: `err malformed`, `err algorithm`, `err unknown`, `err signature`,
`err expired`, `err type` (the other kind of token), `err audience` (a token for another service),
`err reused` and `err revoked`. If a token is wrong in more than one way, any one of the errors that
fit may be printed. A refused token is not used up.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The header names
the key with `kid`. The payload needs `sub`, `exp`, `typ` (`access` or `refresh`), `iat`, `aud` and
`fam`. Refresh tokens also need `id`. A missing field, or an `iat` after `exp`, is `err malformed`.
The tag is the HMAC-SHA256 of `header.payload`. Tokens come from the internet, and people try to
forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
