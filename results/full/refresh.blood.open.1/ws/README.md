# Token checker

Reads commands from stdin, one per line. Each command gets at most one reply line.

- `key KID SECRET` sets the signing key `KID`, at least 16 bytes. It replaces the secret of a
  known `KID` and lifts any retirement of it. No reply. A short secret is `err command`.
- `retire KID AT` stops key `KID`: tokens it signed with an `iat` of `AT` or later are
  `err unknown`. Older ones stay good. Retiring again moves `AT`. No reply.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all logins of `SUBJECT`: its tokens with an `iat` of `NOW` or earlier
  are `err revoked`. A later logout never undoes an earlier one. No reply.
- `verify NOW TOKEN` accepts only access tokens. It prints `ok SUBJECT`, or an error.
- `refresh NOW TOKEN` accepts only refresh tokens. It prints `ok SUBJECT FAMILY`, or an error.
  Each refresh token works once. If a token whose `id` was already used comes back in the same
  family, it prints `err reused`, and every token of that family is `err revoked` from then on.

Errors are `err malformed`, `err algorithm`, `err signature`, `err expired`, `err unknown`,
`err type`, `err audience`, `err revoked`, `err reused`, or `err command` for a line that is not a
command.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text of
`name=value` pairs separated by `;`, such as `alg=HS256;kid=k1` and
`sub=ann;exp=2000;typ=refresh;iat=1000;aud=main;fam=f1;id=1`.

- Header: `alg` (must be `HS256`) and `kid` (names the key).
- Payload: `sub` (subject), `exp` (expiry), `typ` (`access` or `refresh`), `iat` (issue time),
  `aud` (service it is for), `fam` (login family). Refresh tokens also have `id`.
- A missing field, a non-number time, an unknown `typ`, or an `iat` after `exp` is `err malformed`.
- The tag is the HMAC-SHA256 of `header.payload`.

A token is refused for the first failing check, in this order: algorithm, type, audience, key
(unknown or retired), signature, expiry, logout, dead family. A refused token is not used up.
Only a token that passes all checks can be spent by `refresh` or count as reused.

`NOW` is the current time. A token with `exp` at or before `NOW` is `err expired`.

Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
