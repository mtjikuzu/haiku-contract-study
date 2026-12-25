# Token checker

Reads commands from stdin, one per line. Replies are printed in order; commands marked "no reply"
print nothing.

Keys and service
- `key KID SECRET` sets the secret for a key id, at least 16 bytes. Setting a KID again replaces its
  secret and lifts any retirement. No reply. A bad kid or short secret gives `err command`.
- `retire KID AT` stops a key for tokens it signed with an `iat` of AT or later. Retiring again moves
  AT. No reply. An unknown KID gives `err unknown`.
- `service NAME` says which service this checker is for. It starts as `main`. No reply.

Checks
- `verify NOW TOKEN` accepts access tokens only and prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only and prints `ok SUBJECT FAMILY`. Each refresh token
  works once. If a refresh token comes back after it was spent, its family is revoked and the reply is
  `err reused`.
- `logout NOW SUBJECT` ends all logins of a subject: its tokens with an `iat` of NOW or earlier are
  `err revoked`. No reply.

Replies on failure are `err malformed`, `err algorithm`, `err signature`, `err expired`,
`err unknown`, `err audience`, `err type`, `err revoked`, `err reused` or `err command` (for an unknown
command). If a token has more than one fault, any one of the fitting errors may be reported. A refused
token is not spent.

A token is `header.payload.tag`, each part in unpadded base64url. Header and payload are text such
as `alg=HS256;kid=k1` and `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. Every payload has
`sub`, `exp`, `typ` (`access` or `refresh`), `iat`, `aud`, `fam`, and refresh payloads also have `id`.
A missing field, an unknown `typ`, or an `iat` after `exp` is malformed. The tag is the HMAC-SHA256 of
`header.payload`. Tokens come from the internet, and people try to forge, replay and mix them up.

Access tokens expire when NOW reaches `exp`, and so do refresh tokens.

`./check` builds the program and runs the cases in `cases/`.
