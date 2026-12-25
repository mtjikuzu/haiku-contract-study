# Token checker

Reads commands from stdin, one per line. Replies are printed in order.

- `key KID SECRET` sets the secret of key `KID`, at least 16 bytes, and lifts any retirement of it.
  No reply. A short secret is `err command`.
- `retire KID AT` stops key `KID` for tokens issued at `AT` or later; older tokens stay good.
  Retiring again moves `AT`. No reply. An unknown `KID` is `err unknown`.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `logout NOW SUBJECT` revokes all of a subject's tokens issued at `NOW` or earlier. No reply.
  A later logout moves the cutoff later; an earlier one never lowers it.
- `verify NOW TOKEN` accepts access tokens only. Prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only. Prints `ok SUBJECT FAMILY`. Each refresh
  token works once. Presenting a spent one again prints `err reused` and revokes its whole family,
  so that every later token of that family, of both types, is `err revoked`.

Refusals are `err malformed`, `err algorithm`, `err signature`, `err expired`, `err unknown`,
`err type`, `err audience`, `err revoked` or `err reused`. `err command` is an unknown or bad command.
A refused token is not spent. If more than one thing is wrong with a token, any one of the
errors that fit may be printed.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`.

- Header: `alg` (must be `HS256`) and `kid` (the key that signed it).
- Payload: `sub`, `exp`, `typ` (`access` or `refresh`), `iat` (issue time), `aud` (service the token
  is for) and `fam` (the login it belongs to). Refresh tokens also have `id`, unique within the family.
  A missing field, or `iat` after `exp`, is `err malformed`.
- Tag: the HMAC-SHA256 of `header.payload`.

Both types expire when `NOW` reaches `exp`. Tokens come from the internet, and people try to
forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
