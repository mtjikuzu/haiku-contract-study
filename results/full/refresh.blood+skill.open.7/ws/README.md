# Token checker

Reads commands from stdin, one per line. Each command gets one reply line, except where noted.

- `key KID SECRET` sets the signing key `KID`, at least 16 bytes, replacing any earlier secret for
  `KID` and lifting its retirement. No reply. A short secret is `err command`.
- `retire KID AT` stops key `KID`: tokens it signed with an `iat` of `AT` or later are `err unknown`;
  older ones stay good. Retiring again moves `AT`. No reply. An unknown `KID` is `err unknown`.
- `service NAME` says which service this is; it starts as `main`. No reply.
- `verify NOW TOKEN` checks an access token and prints `ok SUBJECT`.
- `refresh NOW TOKEN` checks a refresh token and prints `ok SUBJECT FAMILY`. Each refresh token
  works once. If the same `id` in the same family comes back, the reply is `err reused` and every
  token of that family, of both types, is `err revoked` from then on.
- `logout NOW SUBJECT` ends all of a subject's logins: tokens for that subject with an `iat` of
  `NOW` or earlier are `err revoked`. No reply. A later logout moves the cutoff forward; an earlier
  one does not undo a previous one.

Errors are `err malformed`, `err algorithm`, `err signature`, `err expired`, `err unknown`,
`err audience`, `err type`, `err revoked`, `err reused`, or `err command` for a line that is not a
command. Where more than one error fits a token, the checker reports one of them.

A token is `header.payload.tag`, each part in unpadded base64url. The header is text such as
`alg=HS256;kid=k1`; the tag is the HMAC-SHA256 of `header.payload` under the key named by `kid`.
The payload is text such as `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`, where:

- `sub` is the subject, `exp` the expiry time, `iat` the issue time (`iat` after `exp` is malformed).
- `typ` is `access` or `refresh`. Refresh tokens also carry `id`.
- `aud` is the service the token is for; a token for another service is `err audience`.
- `fam` is the login the token belongs to.

A missing field, or a `typ` other than `access` or `refresh`, is `err malformed`. A token is
expired when `NOW` reaches `exp`. A refused token is not used up.

Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
