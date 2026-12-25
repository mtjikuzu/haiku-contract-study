# Token checker

Reads commands from stdin, one per line. A line that is not a command, or has a bad argument, gets
`err command`.

- `key KID SECRET` sets the secret for a key, at least 16 bytes. Setting a KID again replaces its
  secret and lifts any retirement. No reply.
- `retire KID AT` stops a key: its tokens with an `iat` of AT or later are `err unknown`, older ones
  stay good. Retiring again moves AT. No reply.
- `service NAME` says which service we are. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens with an `iat` of NOW or earlier are
  `err revoked`. A later logout moves the time; an earlier one does not undo it. No reply.
- `verify NOW TOKEN` accepts access tokens only. It prints `ok SUBJECT`, or `err` and one of
  `malformed`, `algorithm`, `unknown`, `signature`, `audience`, `type`, `expired` or `revoked`.
- `refresh NOW TOKEN` accepts refresh tokens only. It prints `ok SUBJECT FAMILY`, or `err` and one of
  the same reasons, or `reused`. Each refresh token works once. If a refresh token comes back after
  it was used (same family and `id`), the family is revoked: `reused`, and then every token of that
  family, of both types, is `revoked`. A refused token is not used up.

A token is `header.payload.tag`, each part in unpadded base64url. The header is text such as
`alg=HS256;kid=k1`, and names the key. The payload is text such as
`sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. Its fields are `sub`, `exp`, `typ`
(`access` or `refresh`), `iat`, `aud`, `fam`, and `id` for refresh tokens. A missing field, or an
`iat` after `exp`, is `malformed`. Both types expire when NOW reaches `exp`. The tag is the
HMAC-SHA256 of `header.payload` under the key. Tokens come from the internet, and people try to
forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
