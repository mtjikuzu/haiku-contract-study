# Token checker

Reads commands from stdin, one per line. A blank line gets no reply. A command that is not one of these gets `err command`.

- `key KID SECRET` sets the signing key KID, at least 16 bytes. Setting a KID again replaces its secret and lifts its retirement. No reply.
- `retire KID AT` stops KID for tokens it signed with an `iat` of AT or later; those are `err unknown`. Older tokens stay good. Retiring again moves AT. No reply.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts access tokens only. It prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only. It prints `ok SUBJECT FAMILY`. Each refresh token works once. If a refresh token comes back, it prints `err reused`, and every token of that family, of both types, is `err revoked` from then on.
- `logout NOW SUBJECT` ends all of SUBJECT's logins: their tokens with an `iat` of NOW or earlier are `err revoked`. No reply.

A refused token prints one of `err malformed`, `err algorithm`, `err signature`, `err expired`, `err unknown`, `err audience`, `err type`, `err revoked` or `err reused`. A refused refresh token is not used up. `err reused` is only for a token with nothing else wrong.

A token is `header.payload.tag`, each part in unpadded base64url. The header is text such as `alg=HS256;kid=k1`, which names the key. The payload is text such as `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`: `typ` is `access` or `refresh`, `iat` is when it was issued, `aud` is the service it is for, and `fam` is the login it belongs to. Refresh tokens also have `id`. A missing field, or an `iat` after `exp`, is malformed. The tag is the HMAC-SHA256 of `header.payload` under the key that `kid` names. Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
