# Token checker

Reads commands from stdin, one per line. Replies are printed one per line, in order.

- `key KID SECRET` sets the signing key KID, at least 16 bytes. It replaces an old secret of the
  same KID and lifts a retirement. No reply. A short secret is `err command`.
- `retire KID AT` stops key KID. Its tokens with an `iat` of AT or later are `err unknown`; older
  ones stay good. Retiring again moves AT. A key we do not have is `err unknown`.
- `service NAME` says which service we are. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts access tokens only and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only and prints `ok SUBJECT FAMILY`. Each refresh
  token works once. A second use of the same `id` in the same family prints `err reused` and
  revokes every token of that family, of both types.
- `logout NOW SUBJECT` revokes all of a subject's tokens with an `iat` of NOW or earlier. No reply.

Errors are `err malformed`, `err algorithm`, `err signature`, `err unknown`, `err expired`,
`err type`, `err audience`, `err revoked` or `err reused`. A bad command is `err command`. If a
token has more than one fault, any of the errors that fit may be printed. `err reused` is only
printed for a token with no other fault. A refused token is not used up.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. Payload fields:
`sub`, `typ` (`access` or `refresh`), `iat`, `exp`, `aud` (the service the token is for), `fam`
(the login it belongs to), and `id` (refresh tokens only). A missing or empty field is malformed,
and so is an `iat` after `exp`. The tag is the HMAC-SHA256 of `header.payload` under the key named
by `kid`. Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
