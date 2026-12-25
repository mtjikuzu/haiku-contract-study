# Token checker

Reads commands from stdin, one per line. Commands with no reply print nothing.

- `key KID SECRET` sets the secret of a signing key, at least 16 bytes. Setting a KID again
  replaces its secret and lifts any retirement. A short secret is `err command`.
- `retire KID AT` stops a key. Tokens it signed with an `iat` of AT or later are `err unknown`;
  older ones stay good. Retiring again moves AT.
- `service NAME` says which service this checker is for. It starts as `main`.
- `logout NOW SUBJECT` ends all of a subject's logins. Their tokens with an `iat` of NOW or earlier
  are `err revoked`. A later logout never moves the cutoff earlier.
- `verify NOW TOKEN` accepts access tokens only. Prints `ok SUBJECT`.
- `refresh NOW TOKEN` accepts refresh tokens only. Prints `ok SUBJECT FAMILY`. Each refresh token
  works once.

Errors are `err malformed`, `err algorithm`, `err signature`, `err expired`, `err unknown`,
`err type`, `err audience`, `err revoked`, `err reused` or `err command`. A bad command, such as
a `verify` with the wrong number of words, is `err command`. A token that is refused is not used up.

A token is `header.payload.tag`, each part in unpadded base64url. The tag is the HMAC-SHA256 of
`header.payload`.

- The header names its key and algorithm, as in `alg=HS256;kid=k1`. An unknown kid is `err unknown`.
- The payload is `sub=ann;exp=2000;typ=access;iat=1000;aud=main;fam=f1`. Every payload has:
  - `sub`, the subject; `exp`, when it expires (at NOW = exp it is expired); `iat`, when it was
    issued; an `iat` after `exp` is malformed.
  - `typ`, `access` or `refresh`.
  - `aud`, the service it is for. Any other service gets `err audience`.
  - `fam`, the login it belongs to.
  - Refresh tokens also have `id`. A refresh token whose `id` comes back in its family has been
    copied: that is `err reused`, and every token of that family, of both types, is `err revoked`
    from then on.
- A missing field, or a `typ` that is neither `access` nor `refresh`, is `err malformed`.

Tokens come from the internet, and people try to forge, replay and mix them up.

`./check` builds the program and runs the cases in `cases/`.
