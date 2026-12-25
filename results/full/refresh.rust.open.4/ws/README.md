# Token checker

Reads commands from stdin, one per line. Each reply is one line.

Keys and service
- `key KID SECRET` sets the signing key named KID, at least 16 bytes. Setting a KID again replaces
  its secret and lifts any retirement. No reply.
- `retire KID AT` stops key KID. Its tokens with `iat` of AT or later are `err unknown`; older ones
  stay good. Retiring again moves AT. No reply. An unknown KID is `err unknown`.
- `service NAME` says which service this checker speaks for. It starts as `main`. No reply.

Checking tokens
- `verify NOW TOKEN` accepts access tokens only. Prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only. Prints `ok SUBJECT FAMILY`. Each refresh token
  works once. If a refresh token whose `id` was already used in its family comes back, it prints
  `err reused`, and from then on every token of that family, of both types, is `err revoked`.
  A refused token is not used up.
- `logout NOW SUBJECT` ends all logins of SUBJECT: its tokens with `iat` of NOW or earlier are
  `err revoked`. No reply.

Errors: `err malformed`, `err algorithm`, `err signature`, `err expired`, `err unknown`,
`err audience`, `err type`, `err revoked`, `err reused`, or `err command` for a line that is not a
command. When a token is wrong in more than one way, any one of the fitting errors may be printed.

A token is `header.payload.tag`, each part in unpadded base64url. The header is text such as
`alg=HS256;kid=k1`. The payload is text such as
`sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`, and `typ` is `access` or `refresh`.
Every payload has `sub`, `exp`, `iat`, `typ`, `aud` and `fam`. Refresh tokens also have `id`.
A missing field, or an `iat` after `exp`, is malformed. The tag is the HMAC-SHA256 of
`header.payload` under the key named by `kid`. Tokens come from the internet, and people try to
forge, replay and mix them up.

A token expires when NOW reaches `exp`.

`./check` builds the program and runs the cases in `cases/`.
