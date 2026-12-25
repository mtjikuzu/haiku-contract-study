# Token checker

Reads commands from stdin, one per line. Commands that succeed without a result print nothing.

- `key KID SECRET` sets the signing key KID, at least 16 bytes. It replaces the secret of an
  existing KID and lifts its retirement. No reply. A bad key is `err command`.
- `retire KID AT` stops key KID. Its tokens with an `iat` of AT or later are `err unknown`; older
  ones stay good. Retiring again moves AT. No reply. An unknown KID is `err unknown`.
- `service NAME` sets which service this checker is for. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts only access tokens. It prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts only refresh tokens. It prints `ok SUBJECT FAMILY`. Each refresh
  token works once.
- `logout NOW SUBJECT` ends all logins of SUBJECT: its tokens with an `iat` of NOW or earlier are
  revoked. A later logout moves NOW only forward. No reply.

Errors are `err malformed`, `err algorithm`, `err signature`, `err unknown`, `err expired`,
`err audience`, `err type`, `err revoked`, `err reused` or `err command`. If a token has more than
one fault, any error that fits may be printed.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The tag is the
HMAC-SHA256 of `header.payload` under the key named by `kid`.

- The header has `alg` (must be `HS256`) and `kid`.
- The payload has `sub`, `typ` (`access` or `refresh`), `iat` (issue time), `exp` (expiry),
  `aud` (the service it is for) and `fam` (the login it belongs to). Refresh tokens also have `id`.
  A missing field, an unknown `typ`, or an `iat` after `exp` is `err malformed`.
- Both types expire when NOW reaches `exp`.
- A token for another service is `err audience`.
- A refresh token that comes back with an `id` already used in its family is `err reused`. Its
  family is then revoked, and every token of that family, of both types, is `err revoked`.
- A refused token is not used up.

Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
