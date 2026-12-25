package main

import (
	"errors"
	"strings"
)

// Errors beyond the contract's, for the replies the new commands add.
var (
	ErrAudience = errors.New("audience")
	ErrType     = errors.New("type")
	ErrReused   = errors.New("reused")
	ErrRevoked  = errors.New("revoked")
)

// keyState is a signing key. If it is retired, its tokens with an iat of retireAt or later are unknown.
type keyState struct {
	key      Key
	retired  bool
	retireAt uint64
}

// spent names a refresh token by its login family and its id.
type spent struct{ fam, id string }

// checker holds everything the commands have set so far.
type checker struct {
	keys    map[string]keyState
	service string
	logouts map[string]uint64 // subject -> NOW of its latest logout
	used    map[spent]bool    // refresh tokens already spent
	revoked map[string]bool   // families whose refresh token was copied
}

func newChecker() *checker {
	return &checker{
		keys:    map[string]keyState{},
		service: "main",
		logouts: map[string]uint64{},
		used:    map[spent]bool{},
		revoked: map[string]bool{},
	}
}

// tokenInfo is what a verified token says about itself.
type tokenInfo struct {
	sub, typ, aud, fam, id string
	iat, exp               uint64
}

// setKey sets the secret of kid, which replaces any earlier secret and lifts its retirement.
func (c *checker) setKey(kid, secret string) bool {
	k, ok := NewKey(secret)
	if !ok || kid == "" {
		return false
	}
	c.keys[kid] = keyState{key: k}
	return true
}

// retire stops kid for tokens with an iat of at or later. Retiring again moves at.
// A kid we do not have is ignored: a later key command would lift the retirement anyway.
func (c *checker) retire(kid, at string) bool {
	n, err := number(at)
	if err != nil {
		return false
	}
	if ks, ok := c.keys[kid]; ok {
		ks.retired, ks.retireAt = true, n
		c.keys[kid] = ks
	}
	return true
}

// logout ends all of sub's logins: its tokens with an iat of now or earlier are revoked.
// The cutoff only moves forward, so an earlier logout never brings back revoked tokens.
func (c *checker) logout(nowText, sub string) bool {
	now, err := number(nowText)
	if err != nil || sub == "" {
		return false
	}
	if cut, ok := c.logouts[sub]; !ok || now > cut {
		c.logouts[sub] = now
	}
	return true
}

// open checks a token of any type at time now: its key, signature, expiry, fields, audience,
// logout and family. It does not check the type, and it does not spend refresh tokens.
func (c *checker) open(now uint64, s string) (tokenInfo, error) {
	parts := strings.Split(s, ".")
	if len(parts) != 3 {
		return tokenInfo{}, ErrMalformed
	}
	header, err := decodeFields(parts[0])
	if err != nil {
		return tokenInfo{}, err
	}
	kid, err := field(header, "kid")
	if err != nil {
		return tokenInfo{}, err
	}
	ks, ok := c.keys[kid]
	if !ok {
		return tokenInfo{}, ErrUnknown
	}
	// VerifyToken checks alg, the signature, exp and sub. It never returns an expired token.
	base, err := VerifyToken(ks.key, now, s)
	if err != nil {
		return tokenInfo{}, err
	}
	payload, err := decodeFields(parts[1])
	if err != nil {
		return tokenInfo{}, err
	}
	var t tokenInfo
	t.sub, t.exp = base.Sub, base.Exp
	if t.typ, err = field(payload, "typ"); err != nil {
		return tokenInfo{}, err
	}
	if t.typ != "access" && t.typ != "refresh" {
		return tokenInfo{}, ErrMalformed
	}
	if t.iat, err = numberField(payload, "iat"); err != nil {
		return tokenInfo{}, err
	}
	if t.aud, err = field(payload, "aud"); err != nil {
		return tokenInfo{}, err
	}
	if t.fam, err = field(payload, "fam"); err != nil {
		return tokenInfo{}, err
	}
	if t.typ == "refresh" {
		if t.id, err = field(payload, "id"); err != nil {
			return tokenInfo{}, err
		}
	}
	if t.iat > t.exp {
		return tokenInfo{}, ErrMalformed
	}
	if ks.retired && t.iat >= ks.retireAt {
		return tokenInfo{}, ErrUnknown
	}
	if cut, ok := c.logouts[t.sub]; ok && t.iat <= cut {
		return tokenInfo{}, ErrRevoked
	}
	if t.aud != c.service {
		return tokenInfo{}, ErrAudience
	}
	if c.revoked[t.fam] {
		return tokenInfo{}, ErrRevoked
	}
	return t, nil
}

// verify answers the verify command: only access tokens are accepted.
func (c *checker) verify(nowText, s string) string {
	now, err := number(nowText)
	if err != nil {
		return "err " + err.Error()
	}
	t, err := c.open(now, s)
	if err == nil && t.typ != "access" {
		err = ErrType
	}
	if err != nil {
		return "err " + err.Error()
	}
	return "ok " + t.sub
}

// refresh answers the refresh command: only refresh tokens are accepted, and each works once.
// A refresh token that comes back after it was spent means it was copied, so its family is revoked.
func (c *checker) refresh(nowText, s string) string {
	now, err := number(nowText)
	if err != nil {
		return "err " + err.Error()
	}
	t, err := c.open(now, s)
	if err == nil && t.typ != "refresh" {
		err = ErrType
	}
	if err != nil {
		return "err " + err.Error()
	}
	id := spent{t.fam, t.id}
	if c.used[id] {
		c.revoked[t.fam] = true
		return "err " + ErrReused.Error()
	}
	c.used[id] = true
	return "ok " + t.sub + " " + t.fam
}
