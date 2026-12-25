# Token checker

Reads commands from stdin, one per line.

- `key KID SECRET` sets the signing key KID, at least 16 bytes. Setting a KID again replaces its
  secret and lifts a retirement. No reply.
- `retire KID AT` stops key KID: tokens it signed with an `iat` of AT or later are `err unknown`;
  older ones stay good. Retiring again moves AT. No reply. An unknown KID is `err unknown`.
- `service NAME` says which service this is. It starts as `main`. No reply.
- `verify NOW TOKEN` accepts access tokens only. It prints `ok SUBJECT`, or `err` followed by one of
  `malformed`, `algorithm`, `unknown`, `signature`, `audience`, `expired`, `type` or `revoked`.
- `refresh NOW TOKEN` accepts refresh tokens only. It prints `ok SUBJECT FAMILY`, or `err` followed
  by one of `malformed`, `algorithm`, `unknown`, `signature`, `audience`, `expired`, `type`,
  `revoked` or `reused`. Each refresh token works once. Presenting a spent one again is `err reused`,
  and revokes its whole family: from then on every token of that family is `err revoked`.
- `logout NOW SUBJECT` ends all of a subject's logins: tokens for that subject with an `iat` of NOW
  or earlier are `err revoked`. A later logout only moves NOW forward. No reply.

Any other command, or a `key` with a secret under 16 bytes, is `err command`.

A token is `header.payload.tag`, each part in unpadded base64url. The header is text such as
`alg=HS256;kid=k1`. The payload is text such as
`sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`, and a refresh token also has `id=...`.
`typ` is `access` or `refresh`, `iat` is when the token was issued, `aud` is the service it is for,
and `fam` is the login it belongs to. A missing field, or an `iat` after `exp`, is `err malformed`.
The tag is the HMAC-SHA256 of `header.payload` under the key named by `kid`. Tokens come from the
internet, and people try to forge, replay and mix them up.

A refused token is not used up. If a token has more than one problem, any error that fits may be
printed; `err reused` is only given to a token with no other problem.

`./check` builds the program and runs the cases in `cases/`.
