# Token checker

Reads commands from stdin, one per line. Each command gets at most one reply line, and
`""` below means the command prints nothing.

- `key KID SECRET` sets the secret of key `KID`, at least 16 bytes, and lifts any retirement of
  `KID`. A secret shorter than 16 bytes is `err command`. No reply.
- `retire KID AT` stops key `KID`: its tokens with an `iat` of `AT` or later are `err unknown`,
  and older ones stay good. Retiring again moves `AT`. An unknown `KID` is `err unknown`. No reply.
- `service NAME` says which service this is. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts access tokens only. It prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only. It prints `ok SUBJECT FAMILY`. Each refresh
  token works once. Presenting a spent one again prints `err reused` and revokes its whole family.
- `logout NOW SUBJECT` ends all of a subject's logins: its tokens with an `iat` of `NOW` or
  earlier are revoked. No reply.

A bad command is `err command`. A bad `NOW` in `verify` or `refresh` is `err malformed`.

Refusals are `err malformed`, `err algorithm`, `err signature`, `err expired`, `err unknown`,
`err type`, `err audience`, `err revoked` or `err reused`. If a token has more than one fault, any
of the errors that fit may be printed. A refused token is not used up.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. The tag is the
HMAC-SHA256 of `header.payload` under the key named by `kid`.

The header has `alg` and `kid`. The payload has `sub`, `exp`, `typ` (`access` or `refresh`), `iat`,
`aud` (the service it is for) and `fam` (the login it belongs to). A refresh token also has `id`.
A missing field, an unknown `typ`, or an `iat` after `exp` is malformed.

Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
