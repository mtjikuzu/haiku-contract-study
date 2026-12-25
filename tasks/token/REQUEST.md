Please add this to the token checker:

1. Several keys. The command becomes `key KID SECRET`, and more than one key can be active. The token's header names its key, as in `alg=HS256;kid=k1`. A token that names a key we do not have gets `err unknown`. A secret under 16 bytes still gets `err command`.
2. One old partner has a short secret. `legacy-key KID SECRET` adds it, whatever its length. That partner signs with the SHA-256 of the secret, written as 64 lowercase hex digits, as the key text.
3. Clocks drift, so allow 60 seconds. A token is good while NOW is less than `exp` plus 60. A payload may also have `nbf`, the time it starts: a token is good once NOW plus 60 reaches `nbf`, and before that it gets `err early`.
