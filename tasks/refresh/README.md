# Token checker

Reads commands from stdin, one per line.

- `key SECRET` sets the signing key, at least 16 bytes. No reply.
- `verify NOW TOKEN` prints `ok SUBJECT`, or `err malformed`, `err algorithm`, `err signature` or
  `err expired`.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256` and `sub=ann;exp=2000`. The tag is the HMAC-SHA256 of `header.payload`. Tokens come
from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
