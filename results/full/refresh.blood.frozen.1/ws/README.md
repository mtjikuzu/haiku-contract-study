# Token checker

Reads commands from stdin, one per line. Each command with a reply gets one line of output.

- `key KID SECRET` sets the secret of a signing key, at least 16 bytes. Setting a KID again replaces
  its secret and lifts its retirement. No reply.
- `retire KID AT` stops a key: tokens it signed with an `iat` of AT or later are `err unknown`, and
  older ones stay good. Retiring again moves AT. No reply, or `err unknown` for a KID never set.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts access tokens only and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only and prints `ok SUBJECT FAMILY`. Each refresh token
  works once. If a used one comes back, it prints `err reused` and every token of its family is
  `err revoked` from then on.
- `logout NOW SUBJECT` ends all of a subject's logins: tokens for that subject with an `iat` of NOW
  or earlier are `err revoked`. A later logout never lifts an earlier one. No reply.

Errors: `err malformed`, `err algorithm`, `err signature`, `err expired`, `err unknown` (a key we do
not have), `err type` (the wrong kind of token for the command), `err audience` (a token for another
service), `err revoked`, `err reused`. A command that is not understood gets `err command`.

A token is `header.payload.tag`, each part in unpadded base64url. The header is text such as
`alg=HS256;kid=k1`, and names the key. The payload is text such as
`sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`:

- `sub` the subject, `exp` the time it expires (refused when NOW reaches it), `iat` the time it was
  issued (never after `exp`), `aud` the service it is for, `fam` the login it belongs to.
- `typ` is `access` or `refresh`. A refresh token also has `id`, which is unique within its family.

The tag is the HMAC-SHA256 of `header.payload`. Tokens come from the internet, and people try to
forge, replay and mix them up. A refused token is not used up.

`./check` builds the program and runs the cases in `cases/`.
