# Token checker

Reads commands from stdin, one per line. Each command gets one reply line, except where noted.

- `key KID SECRET` sets the signing secret for key `KID`, at least 16 bytes (otherwise `err command`).
  Setting a KID again replaces its secret and lifts any retirement. No reply.
- `retire KID AT` stops key `KID`: tokens it signed with an `iat` of `AT` or later are `err unknown`;
  older ones stay good. Retiring again moves `AT`. A KID we do not have is ignored. No reply.
- `service NAME` says which service this checker serves. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens with an `iat` of `NOW` or earlier are
  `err revoked`. A later logout moves the time on; an earlier one does not undo it. No reply.
- `verify NOW TOKEN` accepts access tokens only and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only and prints `ok SUBJECT FAMILY`. Each refresh token
  works once. If a token that is otherwise good comes back with the same `id` in the same family, it is
  `err reused` and the whole family is revoked.

Errors: `err malformed`, `err algorithm`, `err signature`, `err expired`, `err unknown` (no key, or a
retired one), `err audience` (token for another service), `err type` (wrong token type), `err revoked`
(logged out, or family revoked), `err reused`, or `err command` (unknown or badly formed command). If a
token is wrong in more than one way, any one of the fitting errors may be given. A refused token is not
used up.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. Every payload has
`sub`, `exp`, `typ` (`access` or `refresh`), `iat` (issue time), `aud` (service) and `fam` (login); refresh
tokens also have `id`. A missing field, an unknown `typ`, or an `iat` after `exp` is `err malformed`.
The tag is the HMAC-SHA256 of `header.payload` under the key named by `kid`. Tokens come from the
internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
