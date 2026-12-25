# Token checker

Reads commands from stdin, one per line. Tokens are short-lived access tokens and refresh tokens.

- `key KID SECRET` sets the signing key `KID`, at least 16 bytes. It replaces the secret of an
  existing `KID` and lifts its retirement. No reply. A short secret is `err command`.
- `retire KID AT` stops a key. Its tokens with an `iat` of `AT` or later are `err unknown`; older
  ones stay good. Retiring again moves `AT`. No reply.
- `service NAME` says which service this is. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens, of both types, with an `iat` of
  `NOW` or earlier are `err revoked`. A later logout never lifts an earlier one. No reply.
- `verify NOW TOKEN` accepts only access tokens. Prints `ok SUBJECT`, or an error.
- `refresh NOW TOKEN` accepts only refresh tokens. Prints `ok SUBJECT FAMILY`, or an error.

Errors: `err malformed`, `err algorithm`, `err signature`, `err expired`, `err unknown`,
`err audience`, `err type`, `err revoked`, `err reused`. An unknown or badly formed command is
`err command`, and a `NOW` that is not a number is `err malformed`. If a token has more than one
thing wrong, any one of the fitting errors may be printed.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The tag is the
HMAC-SHA256 of `header.payload` under the key named by `kid`.

Every payload has:

- `sub`, the subject; `exp`, when it expires (`NOW` reaching `exp` expires it); `iat`, when it was
  issued (an `iat` after `exp` is malformed).
- `typ`, `access` or `refresh`.
- `aud`, the service it is for. A token for another service is `err audience`.
- `fam`, the login it belongs to. Refresh tokens also have `id`.

A refresh token works once. If a refresh token whose `id` was already used in its family comes
back, it is `err reused`, and from then on every token of that family, of both types, is
`err revoked`. A refused token is not used up.

Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
