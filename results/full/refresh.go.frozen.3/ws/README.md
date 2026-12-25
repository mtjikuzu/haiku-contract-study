# Token checker

Reads commands from stdin, one per line. Replies are printed one per line; a command with no reply prints nothing.

Keys and services:

- `key KID SECRET` sets the secret of key KID, at least 16 bytes. Setting a KID again replaces its secret and lifts
  its retirement. No reply. A bad KID or short secret is `err command`, and changes nothing.
- `retire KID AT` stops key KID for tokens with an `iat` of AT or later, which are then `err unknown`. Older
  tokens stay good. Retiring again moves AT. An unknown KID is `err unknown`.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.

Checking tokens:

- `verify NOW TOKEN` checks an access token and prints `ok SUBJECT`.
- `refresh NOW TOKEN` checks a refresh token, spends it and prints `ok SUBJECT FAMILY`. Each refresh token works
  once. Presenting a spent `id` again in the same family prints `err reused`, and from then on every token of that
  family, of both types, is `err revoked`. A refused token is not spent.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens, of both types, with an `iat` of NOW or earlier
  are `err revoked`. A later logout moves NOW forward; an earlier one does nothing. No reply.

Errors are `err malformed`, `err algorithm`, `err signature`, `err expired`, `err unknown`, `err type`,
`err audience`, `err reused`, `err revoked` or `err command`. A bad number in NOW or AT is `err malformed`.
If a token is wrong in more than one way, any one of the fitting errors may be printed.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;typ=access;iat=1000;exp=2000;aud=main;fam=f1`. Fields:

- header: `alg` (must be `HS256`) and `kid` (the key that signed it).
- payload: `sub` (subject), `typ` (`access` or `refresh`), `iat` (issued at), `exp` (expires when NOW reaches it,
  so a token with `iat` after `exp` is malformed), `aud` (the service it is for), `fam` (the login it belongs to),
  and `id`, which refresh tokens must have.

A missing field is `err malformed`. The tag is the HMAC-SHA256 of `header.payload` under the key named by `kid`.
Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
