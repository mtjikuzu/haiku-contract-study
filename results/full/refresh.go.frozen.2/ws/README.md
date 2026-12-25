# Token checker

Reads commands from stdin, one per line. Each command gets one reply, except where noted.

- `key KID SECRET` sets the signing key KID, at least 16 bytes. Setting a KID again replaces its
  secret and lifts any retirement. No reply.
- `retire KID AT` stops key KID: its tokens with an `iat` of AT or later are `err unknown`, older
  ones stay good. Retiring again moves AT. No reply.
- `service NAME` says which service this is; it starts as `main`. No reply.
- `verify NOW TOKEN` accepts access tokens only. Prints `ok SUBJECT`, or `err malformed`,
  `err algorithm`, `err signature`, `err expired`, `err unknown`, `err type`, `err audience` or
  `err revoked`.
- `refresh NOW TOKEN` accepts refresh tokens only. Prints `ok SUBJECT FAMILY` and spends the token,
  so it works once. A refused token is not spent. If a spent token comes back and nothing else is
  wrong with it, prints `err reused` and revokes the whole family. Otherwise the same errors as
  `verify`.
- `logout NOW SUBJECT` revokes all of SUBJECT's tokens with an `iat` of NOW or earlier. A later
  logout never undoes an earlier one. No reply.

A token is `header.payload.tag`, each part in unpadded base64url. The header is text such as
`alg=HS256;kid=k1`, and the tag is the HMAC-SHA256 of `header.payload` under the key named by `kid`.
The payload is text such as `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. Every payload
has `sub`, `exp`, `typ` (`access` or `refresh`), `iat`, `aud` and `fam` (the login). Refresh
payloads also have `id`. A missing field, or an `iat` after `exp`, is `err malformed`.

Tokens come from the internet, and people try to forge, replay, reuse and mix them up.

`./check` builds the program and runs the cases in `cases/`.
