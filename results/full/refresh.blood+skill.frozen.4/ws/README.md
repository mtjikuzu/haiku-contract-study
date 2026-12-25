# Token checker

Reads commands from stdin, one per line. Commands with no reply print nothing. An unknown or
badly formed command prints `err command`.

- `key KID SECRET` sets the secret of key `KID`, at least 16 bytes. Setting a `KID` again replaces
  its secret and lifts any retirement. No reply.
- `retire KID AT` stops key `KID`: tokens it signed with `iat` of `AT` or later are `err unknown`,
  and older ones stay good. Retiring again moves `AT`. No reply. An unknown `KID` prints `err unknown`.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts access tokens only. Prints `ok SUBJECT`, or one of the errors below.
- `refresh NOW TOKEN` accepts refresh tokens only. A good one prints `ok SUBJECT FAMILY`. Each
  refresh token works once. If a token whose `id` was already used in its family comes back, it
  prints `err reused`, and from then on every token of that family, of both types, is `err revoked`.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens with `iat` of `NOW` or earlier
  are `err revoked`. A later logout never lifts an earlier one. No reply.

Errors: `err malformed`, `err algorithm`, `err signature`, `err unknown`, `err expired`,
`err type`, `err audience`, `err revoked`, `err reused`. A token with more than one fault may get
any of the errors that fit. `err reused` is only given for a token with nothing else wrong, and a
refused token is not used up.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. Payloads have
`sub`, `exp`, `typ` (`access` or `refresh`), `iat`, `aud` and `fam`. Refresh tokens also have `id`.
`iat` must not be after `exp`. The tag is the HMAC-SHA256 of `header.payload` under the key named by
`kid`. Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
