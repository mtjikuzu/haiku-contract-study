# Token checker

Reads commands from stdin, one per line.

- `key KID SECRET` sets the signing key `KID`, at least 16 bytes, and lifts any retirement of it.
  No reply. A short secret is `err command`.
- `retire KID AT` stops a key: its tokens with an `iat` of AT or later are `err unknown`. Retiring
  again moves AT. No reply.
- `service NAME` says which service the checker is for. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts access tokens only and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only and prints `ok SUBJECT FAMILY`. Each refresh
  token works once. Reusing one revokes its whole family.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens with an `iat` of NOW or earlier
  are revoked. No reply.

Errors are `err malformed`, `err algorithm`, `err signature`, `err unknown`, `err expired`,
`err type`, `err audience`, `err revoked`, `err reused`, or `err command` for an unknown or
badly formed command. A token that is refused is not used up.

A token is `header.payload.tag`, each part in unpadded base64url. The header is text such as
`alg=HS256;kid=k1`. The payload is text such as
`sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. A refresh token also has `id`. `typ` is
`access` or `refresh`, `iat` is when the token was issued, `aud` is the service it is for, and
`fam` is the login it belongs to. An `iat` after `exp` is malformed. The tag is the HMAC-SHA256
of `header.payload`. Tokens come from the internet, and people try to forge, replay and mix them
up.

`./check` builds the program and runs the cases in `cases/`.
