# Token checker

Reads commands from stdin, one per line. Each command gets a reply, or none where stated.

- `key KID SECRET` sets the signing key named KID, at least 16 bytes; a shorter secret is `err command`.
  Setting a KID again replaces its secret and lifts any retirement. No reply.
- `retire KID AT` stops a key. Tokens it signed with an `iat` of AT or later are `err unknown`; older
  ones stay good. Retiring again moves AT. An unknown KID is `err unknown`. No reply.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.
- `logout NOW SUBJECT` ends all of a subject's logins: tokens for that subject with an `iat` of NOW or
  earlier are `err revoked`. Of several logouts for a subject, the latest NOW counts. No reply.
- `verify NOW TOKEN` accepts access tokens only and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only and prints `ok SUBJECT FAMILY`. Each refresh token
  works once. If a refresh token comes back after it was used, it is `err reused`, and from then on
  every token of its family is `err revoked`.

Errors: `err malformed`, `err algorithm`, `err signature`, `err expired`, `err unknown`, `err type`
(an access token given to `refresh`, or a refresh token given to `verify`), `err audience` (a token for
another service), `err reused`, `err revoked`, and `err command` for a command it does not understand.
If a token is wrong in more than one way, any one of the matching errors may be printed. A refused
token is not used up.

A token is `header.payload.tag`, each part in unpadded base64url. The header is text such as
`alg=HS256;kid=k1`: `alg` must be `HS256`, and `kid` names the key. The payload is text such as
`sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`:

- `sub` the subject, `exp` when it expires (it is expired from the moment NOW reaches `exp`),
- `typ` `access` or `refresh`,
- `iat` when it was issued; it must not be after `exp`,
- `aud` the service it is for,
- `fam` the login it belongs to,
- `id` (refresh tokens only) identifies the refresh token within its family.

A field that is missing, or an unknown `typ`, is `err malformed`. The tag is the HMAC-SHA256 of
`header.payload`. Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
