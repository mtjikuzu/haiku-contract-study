package main

import (
	"crypto/hmac"
	"crypto/sha256"
	"errors"
)

// The contract of the token checker: what a key is, what state the checker keeps, and what a
// verified token promises.

var (
	ErrMalformed = errors.New("malformed")
	ErrAlgorithm = errors.New("algorithm")
	ErrSignature = errors.New("signature")
	ErrExpired   = errors.New("expired")
	ErrUnknown   = errors.New("unknown")
	ErrAudience  = errors.New("audience")
	ErrType      = errors.New("type")
	ErrRevoked   = errors.New("revoked")
	ErrReused    = errors.New("reused")
)

// Key is a signing key: at least 16 bytes. Make one with NewKey.
type Key struct{ s string }

func NewKey(s string) (Key, bool) {
	if len(s) < 16 {
		return Key{}, false
	}
	return Key{s}, true
}

// Claims are the fields of a verified token.
type Claims struct {
	Kid string
	Sub string
	Typ string // "access" or "refresh"
	Aud string
	Fam string
	Iat uint64
	Exp uint64
	ID  string // refresh tokens only
}

// MacOK reports whether tag is the HMAC-SHA256 of data under key, compared in constant time.
func MacOK(key Key, data string, tag []byte) bool {
	if len(tag) != 32 {
		panic("MacOK: a tag is 32 bytes")
	}
	m := hmac.New(sha256.New, []byte(key.s))
	m.Write([]byte(data))
	return hmac.Equal(m.Sum(nil), tag)
}

type keyState struct {
	secret   Key
	retired  bool
	retireAt uint64 // tokens this key signed with iat >= retireAt are refused, once retired
}

// useKey names one refresh token: its family and its id.
type useKey struct{ fam, id string }

// Checker is everything the checker has been told so far.
type Checker struct {
	keys    map[string]*keyState
	service string
	logouts map[string]uint64 // subject -> latest logout NOW; tokens with iat <= it are revoked
	revoked map[string]bool   // family -> revoked
	used    map[useKey]bool   // refresh tokens already spent
}

func NewChecker() *Checker {
	return &Checker{
		keys:    map[string]*keyState{},
		service: "main",
		logouts: map[string]uint64{},
		revoked: map[string]bool{},
		used:    map[useKey]bool{},
	}
}

// SetKey sets the secret for kid, replacing any earlier one and lifting any retirement.
func (c *Checker) SetKey(kid string, key Key) {
	c.keys[kid] = &keyState{secret: key}
}

// Retire stops kid from signing tokens with iat >= at. Retiring again moves at. It reports false
// if there is no such key.
func (c *Checker) Retire(kid string, at uint64) bool {
	k, ok := c.keys[kid]
	if !ok {
		return false
	}
	k.retired = true
	k.retireAt = at
	return true
}

// SetService names the service this checker is for.
func (c *Checker) SetService(name string) {
	c.service = name
}

// Logout revokes every token of sub issued at or before now. A later logout never lifts an earlier one.
func (c *Checker) Logout(now uint64, sub string) {
	if last, ok := c.logouts[sub]; !ok || now > last {
		c.logouts[sub] = now
	}
}

// Verify checks an access token at time now. Whatever it returns has not expired.
func (c *Checker) Verify(now uint64, token string) (Claims, error) {
	return c.check(now, "access", token)
}

// Refresh checks a refresh token at time now and spends it. Each refresh token works once; if one
// comes back after it was spent, its family is revoked. Whatever it returns has not expired.
func (c *Checker) Refresh(now uint64, token string) (Claims, error) {
	cl, err := c.check(now, "refresh", token)
	if err != nil {
		return Claims{}, err
	}
	u := useKey{cl.Fam, cl.ID}
	if c.used[u] {
		c.revoked[cl.Fam] = true
		return Claims{}, ErrReused
	}
	c.used[u] = true
	return cl, nil
}

// check runs every test that does not spend a token. A refused token changes nothing.
func (c *Checker) check(now uint64, want string, token string) (claims Claims, err error) {
	defer func() {
		if err == nil && claims.Exp <= now {
			panic("check: must not return an expired token")
		}
	}()
	p, err := parseToken(token)
	if err != nil {
		return Claims{}, err
	}
	claims = p.claims
	if p.alg != "HS256" {
		return Claims{}, ErrAlgorithm
	}
	k, ok := c.keys[claims.Kid]
	if !ok || (k.retired && claims.Iat >= k.retireAt) {
		return Claims{}, ErrUnknown
	}
	if len(p.tag) != 32 || !MacOK(k.secret, p.signed, p.tag) {
		return Claims{}, ErrSignature
	}
	if claims.Aud != c.service {
		return Claims{}, ErrAudience
	}
	if claims.Exp <= now {
		return Claims{}, ErrExpired
	}
	if claims.Typ != want {
		return Claims{}, ErrType
	}
	if at, ok := c.logouts[claims.Sub]; ok && claims.Iat <= at {
		return Claims{}, ErrRevoked
	}
	if c.revoked[claims.Fam] {
		return Claims{}, ErrRevoked
	}
	return claims, nil
}
