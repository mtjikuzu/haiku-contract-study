# Token checker

Reads commands from stdin, one per line, and prints one reply per question. The checker starts
with no keys, no retirements and service `main`.

- `key KID SECRET` sets the signing key `KID`, at least 16 bytes. Setting a KID again replaces its
  secret and lifts any retirement. No reply. A bad form, or a short secret, is `err command`.
- `retire KID AT` stops key `KID`: its tokens with an `iat` of AT or later are `err unknown`, and
  older ones stay good. Retiring again moves AT. An unknown KID is ignored. No reply.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens, of both types, with an `iat` of
  NOW or earlier are `err revoked`. A later logout never lifts an earlier one. No reply.
- `verify NOW TOKEN` accepts only access tokens. It prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts only refresh tokens. It prints `ok SUBJECT FAMILY`. Each refresh
  token works once. Using the same `id` again in the same family prints `err reused`, and from then
  on every token of that family, of both types, is `err revoked`.

Errors are `err malformed`, `err algorithm`, `err signature`, `err unknown`, `err expired`,
`err type`, `err audience`, `err revoked`, `err reused`, or `err command` for a bad command line.
If a token has more than one fault, any fitting error may be printed. A refused token is not used
up, and `err reused` is only for a token with nothing else wrong.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The header's
`alg` must be `HS256` and its `kid` names the key. The payload has `sub`, `exp`, `typ` (`access` or
`refresh`), `iat` (issue time), `aud` (the service it is for) and `fam` (the login it belongs to).
Refresh tokens also have `id`. A missing field, or an `iat` after `exp`, is `err malformed`. The tag
is the HMAC-SHA256 of `header.payload` under the key. Tokens come from the internet, and people try
to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
