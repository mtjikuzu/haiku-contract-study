# Token checker

Reads commands from stdin, one per line. Replies are printed one per line; commands marked "no reply"
print nothing.

- `key KID SECRET` sets the secret of a signing key, at least 16 bytes. Setting a KID again replaces
  its secret and lifts its retirement. No reply.
- `retire KID AT` stops a key: its tokens with an `iat` of AT or later are `err unknown`, and older
  ones stay good. Retiring again moves AT. No reply.
- `service NAME` says which service this is. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens (of both types) with an `iat` of NOW
  or earlier are `err revoked`. The cutoff only moves forward. No reply.
- `verify NOW TOKEN` accepts access tokens only. It prints `ok SUBJECT`, or one of the errors below.
- `refresh NOW TOKEN` accepts refresh tokens only. It prints `ok SUBJECT FAMILY`, or one of the errors
  below. Each refresh token works once. If a spent one comes back, it prints `err reused`, and from then
  on every token of that family is `err revoked`.

`verify` and `refresh` need at least one key; before that they reply `err command`.

Errors: `err malformed`, `err algorithm`, `err signature`, `err unknown` (no such key, or a retired key
with a new enough token), `err expired`, `err audience` (the token is for another service), `err type`
(the wrong kind of token), `err revoked`, `err reused`. If a token has more than one problem, any one
of the errors that fit may be printed.

A token is `header.payload.tag`, each part in unpadded base64url. The header is text such as
`alg=HS256;kid=k1`, and the tag is the HMAC-SHA256 of `header.payload` under the key named by `kid`.
The payload is text such as `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. Every payload has
`sub`, `exp`, `typ` (`access` or `refresh`), `iat`, `aud` and `fam`. Refresh tokens also have `id`.
A token whose `iat` is after its `exp` is malformed.

Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
