# Token checker

Reads commands from stdin, one per line. Each command gets one reply, except where noted.

- `key KID SECRET` sets the signing key KID, at least 16 bytes. Setting a KID again replaces its
  secret and lifts any retirement. No reply. A short secret is `err command`.
- `retire KID AT` stops KID for tokens with an `iat` of AT or later. Older ones stay good. Retiring
  again moves AT. No reply, or `err unknown` if KID is not a known key.
- `service NAME` says which service this is. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts access tokens only and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only and prints `ok SUBJECT FAMILY`. Each refresh token
  works once. Presenting a used one again prints `err reused` and revokes its whole family.
- `logout NOW SUBJECT` ends all of SUBJECT's logins: their tokens with an `iat` of NOW or earlier
  become revoked. No reply.

Refusals are `err malformed`, `err algorithm`, `err signature`, `err unknown`, `err audience`,
`err type`, `err expired`, `err revoked` or `err reused`. Unknown or badly formed commands are
`err command`. A refused token is not used up.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;iat=1000;aud=main;fam=f1;typ=access`. Refresh tokens
also have `id`. `typ` is `access` or `refresh`. `aud` names the service the token is for, and `fam`
the login it belongs to. The tag is the HMAC-SHA256 of `header.payload` under the key named by `kid`.
A token with `iat` after `exp` is malformed. Tokens come from the internet, and people try to forge,
replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
