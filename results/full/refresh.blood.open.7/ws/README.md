# Token checker

Reads commands from stdin, one per line. Commands marked "no reply" print nothing.

- `key KID SECRET` sets the signing key KID. The secret is at least 16 bytes; a shorter one is
  `err command`. Setting a KID again replaces its secret and lifts any retirement. No reply.
- `retire KID AT` stops key KID for tokens it signed with an `iat` of AT or later. Older tokens
  stay good. Retiring again moves AT. No reply.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts only access tokens. It prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts only refresh tokens. It prints `ok SUBJECT FAMILY`. Each refresh
  token works once.
- `logout NOW SUBJECT` ends all of SUBJECT's logins: its tokens with an `iat` of NOW or earlier
  are revoked. No reply.

Replies to `verify` and `refresh` on a refused token are one of:

- `err malformed`: bad structure, a missing or bad field, `iat` after `exp`, or an unknown `typ`.
- `err algorithm`: `alg` is not `HS256`.
- `err unknown`: the key named by `kid` is not known, or is retired for this `iat`.
- `err signature`: the tag does not match.
- `err expired`: NOW has reached `exp`.
- `err audience`: `aud` is not this service.
- `err type`: the token is the other type from the command.
- `err revoked`: the subject has logged out since the token was issued, or the family has been
  revoked.
- `err reused`: a refresh token that was already used came back. Its family is now revoked.

Any other line gets `err command`.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=refresh;iat=1000;aud=main;fam=f1;id=7`. The tag
is the HMAC-SHA256 of `header.payload`, under the key named by `kid`. Payload fields are `sub`
(subject), `exp` (expiry), `iat` (issue time), `typ` (`access` or `refresh`), `aud` (service),
`fam` (login family) and, for refresh tokens, `id`. Tokens come from the internet, and people try
to forge, replay and mix them up.

When a token is refused for several reasons, any one of the fitting errors may be reported. A
refused token is not spent: a refresh token counts as used only when it is accepted.

`./check` builds the program and runs the cases in `cases/`.
