# Token checker

Reads commands from stdin, one per line.

- `key KID SECRET` sets the signing key `KID`, at least 16 bytes. Setting a KID again replaces its
  secret and lifts a retirement. No reply.
- `retire KID AT` stops key `KID`: its tokens with an `iat` of `AT` or later are `err unknown`;
  older ones stay good. Retiring again moves `AT`. No reply.
- `service NAME` says which service this checker is for. Starts as `main`. No reply.
- `logout NOW SUBJECT` ends all logins of `SUBJECT`: its tokens with an `iat` of `NOW` or earlier
  are `err revoked`. A later logout moves the cut-off later. No reply.
- `verify NOW TOKEN` accepts access tokens only. Prints `ok SUBJECT`, or `err malformed`,
  `err algorithm`, `err unknown`, `err signature`, `err expired`, `err type`, `err audience` or
  `err revoked`.
- `refresh NOW TOKEN` accepts refresh tokens only. Prints `ok SUBJECT FAMILY`, or the same errors.
  Each refresh token works once. If a spent one comes back in the same family, the reply is
  `err reused`, and every token of that family, of both types, is `err revoked` from then on.

Malformed command lines print `err command`.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The tag is the
HMAC-SHA256 of `header.payload`, under the key named by `kid`.

Payload fields: `sub` (subject), `exp` (expiry; expired when `NOW` reaches it), `iat` (issue time;
after `exp` is malformed), `typ` (`access` or `refresh`), `aud` (the service it is for), `fam` (the
login it belongs to). Refresh tokens also have `id`. A missing field is `err malformed`.

A refused token is not used up. Tokens come from the internet, and people try to forge, replay and
mix them up.

`./check` builds the program and runs the cases in `cases/`.
