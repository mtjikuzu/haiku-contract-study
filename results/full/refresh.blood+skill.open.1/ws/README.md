# Token checker

Reads commands from stdin, one per line, and prints one reply per question.

- `key KID SECRET` sets the signing key `KID`, at least 16 bytes, replacing any earlier secret for it
  and lifting its retirement. A secret that is too short is `err command`. No reply.
- `retire KID AT` stops `KID`: tokens it signed with an `iat` of AT or later are `err unknown`, and
  older ones stay good. Retiring again moves AT. No reply.
- `service NAME` says which service this checker serves. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts access tokens only and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only and prints `ok SUBJECT FAMILY`. Each refresh token
  works once. Presenting one again prints `err reused` and revokes its whole family.
- `logout NOW SUBJECT` ends all of a subject's logins: their tokens (both types) with an `iat` of NOW
  or earlier are revoked. A later logout moves that line; an earlier one never moves it back. No reply.

Errors: `err malformed`, `err algorithm`, `err signature`, `err unknown`, `err audience`, `err type`,
`err expired`, `err revoked`, `err reused`, or `err command` for a line that is not a command. A bad
number in `retire` or `logout` is `err command`; in `verify` or `refresh` it is `err malformed`.
A token that is refused is not used up.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;typ=access;iat=1000;exp=2000;aud=main;fam=f1`. The header names
the key by `kid` and must say `alg=HS256`. The payload has `sub`, `typ` (`access` or `refresh`),
`iat` (issued), `exp`, `aud` (the service) and `fam` (the login); refresh tokens also have `id`.
A missing field, an unknown `typ`, or an `iat` after `exp` is malformed. The tag is the HMAC-SHA256
of `header.payload`. Tokens come from the internet, and people try to forge, replay and mix them up.

When more than one thing is wrong with a token, the checker reports the first that applies in this
order: malformed, algorithm, unknown key, signature, retired key, audience, type, expiry, logout,
revoked family, reuse.

State lives in memory for one run; the checker reads all of stdin before it answers.

`./check` builds the program and runs the cases in `cases/`.
