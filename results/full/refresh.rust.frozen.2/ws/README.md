# Token checker

Reads commands from stdin, one per line. Every reply is one line; a command that has no reply
prints nothing.

- `key KID SECRET` sets the signing key `KID`, at least 16 bytes. A `KID` that is set again gets the
  new secret and loses any retirement. No reply. A short secret is `err command`.
- `retire KID AT` stops `KID` for tokens with an `iat` of `AT` or later. Older tokens stay good.
  Retiring again moves `AT`. No reply. An unknown `KID` is `err unknown`.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts an access token and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts a refresh token and prints `ok SUBJECT FAMILY`. Each refresh token
  works once. If a spent `id` comes back in the same family, the reply is `err reused`, and every
  token of that family is `err revoked` from then on.
- `logout NOW SUBJECT` revokes all of the subject's tokens, of both types, with an `iat` of `NOW`
  or earlier. No reply.

A token is `header.payload.tag`, each part in unpadded base64url. The header is text such as
`alg=HS256;kid=k1`. The payload is text such as `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`:
`sub`, `exp`, `typ` (`access` or `refresh`), `iat`, `aud` (the service) and `fam` (the login) are
required, and a refresh token also has `id`. The tag is the HMAC-SHA256 of `header.payload` under
the key named by `kid`.

Replies: `ok ...`, or `err` with one of `malformed`, `algorithm`, `signature`, `unknown`,
`audience`, `type`, `expired`, `revoked` or `reused`. `err command` is a line that is not a command.
A token that is refused is not used up.

Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
