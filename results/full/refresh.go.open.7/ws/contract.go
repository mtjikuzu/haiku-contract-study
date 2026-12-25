package main

import (
	"crypto/hmac"
	"crypto/sha256"
	"errors"
	"strings"
)

// The contract of the token checker: what a key is, what a verified token promises, and what the
// checker remembers between commands (retired keys, logouts, revoked families, spent refresh tokens).

var (
	ErrMalformed = errors.New("malformed")
	ErrAlgorithm = errors.New("algorithm")
	ErrSignature = errors.New("signature")
	ErrExpired   = errors.New("expired")
	ErrEarly     = errors.New("early")
	ErrUnknown   = errors.New("unknown")
	ErrAudience  = errors.New("audience")
	ErrType      = errors.New("type")
	ErrReused    = errors.New("reused")
	ErrRevoked   = errors.New("revoked")
)

// Key is a signing key: at least 16 bytes. Make one with NewKey.
type Key struct{ s string }

func NewKey(s string) (Key, bool) {
	if len(s) < 16 {
		return Key{}, false
	}
	return Key{s}, true
}

// Claims are the promises of a verified token.
type Claims struct {
	Sub string // the subject (the user)
	Typ string // "access" or "refresh"
	Aud string // the service the token is for
	Fam string // the login (family) the token belongs to
	ID  string // refresh tokens only
	Iat uint64
	Exp uint64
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
	key      Key
	retired  bool
	retireAt uint64 // tokens signed with iat >= retireAt are refused once retired
}

type spent struct{ fam, id string }

// Checker is the state the checker keeps between commands.
type Checker struct {
	Service string               // the service this checker is for
	keys    map[string]*keyState // kid -> key
	logouts map[string]uint64    // subject -> latest logout time
	revoked map[string]bool      // families that are revoked
	used    map[spent]bool       // refresh tokens already used
}

func NewChecker() *Checker {
	return &Checker{
		Service: "main",
		keys:    map[string]*keyState{},
		logouts: map[string]uint64{},
		revoked: map[string]bool{},
		used:    map[spent]bool{},
	}
}

// SetKey sets the secret of kid. A new secret also lifts any retirement of kid.
func (c *Checker) SetKey(kid string, key Key) {
	c.keys[kid] = &keyState{key: key}
}

// Retire stops kid from signing new tokens: tokens with iat >= at are refused from now on.
// It reports false when there is no such key.
func (c *Checker) Retire(kid string, at uint64) bool {
	ks, ok := c.keys[kid]
	if !ok {
		return false
	}
	ks.retired = true
	ks.retireAt = at
	return true
}

// Logout revokes every token of sub issued at or before now. The latest logout counts.
func (c *Checker) Logout(now uint64, sub string) {
	if old, ok := c.logouts[sub]; !ok || now > old {
		c.logouts[sub] = now
	}
}

// Verify checks an access token at time now.
func (c *Checker) Verify(now uint64, token string) (Claims, error) {
	cl, err := c.check(now, token)
	if err != nil {
		return Claims{}, err
	}
	if cl.Typ != "access" {
		return Claims{}, ErrType
	}
	return cl, nil
}

// Refresh spends a refresh token at time now. Each refresh token works once. Using one a second
// time means it was copied: the whole family is revoked.
func (c *Checker) Refresh(now uint64, token string) (Claims, error) {
	cl, err := c.check(now, token)
	if err != nil {
		return Claims{}, err
	}
	if cl.Typ != "refresh" {
		return Claims{}, ErrType
	}
	s := spent{cl.Fam, cl.ID}
	if c.used[s] {
		c.revoked[cl.Fam] = true
		return Claims{}, ErrReused
	}
	c.used[s] = true
	return cl, nil
}

// check does every test that applies to both token types. A token that fails any test is not
// used up. Whatever it returns has not expired.
func (c *Checker) check(now uint64, token string) (claims Claims, err error) {
	defer func() {
		if err == nil && claims.Exp <= now {
			panic("check: must not return an expired token")
		}
	}()
	parts := strings.Split(token, ".")
	if len(parts) != 3 {
		return Claims{}, ErrMalformed
	}
	header, err := decodeFields(parts[0])
	if err != nil {
		return Claims{}, err
	}
	payload, err := decodeFields(parts[1])
	if err != nil {
		return Claims{}, err
	}
	tag, err := decode(parts[2])
	if err != nil {
		return Claims{}, err
	}
	alg, err := field(header, "alg")
	if err != nil {
		return Claims{}, err
	}
	if alg != "HS256" {
		return Claims{}, ErrAlgorithm
	}
	kid, err := field(header, "kid")
	if err != nil {
		return Claims{}, err
	}
	ks, ok := c.keys[kid]
	if !ok {
		return Claims{}, ErrUnknown
	}
	if len(tag) != 32 || !MacOK(ks.key, parts[0]+"."+parts[1], tag) {
		return Claims{}, ErrSignature
	}
	cl, err := claimsOf(payload)
	if err != nil {
		return Claims{}, err
	}
	if ks.retired && cl.Iat >= ks.retireAt {
		return Claims{}, ErrUnknown
	}
	if cl.Exp <= now {
		return Claims{}, ErrExpired
	}
	if cl.Aud != c.Service {
		return Claims{}, ErrAudience
	}
	if at, ok := c.logouts[cl.Sub]; ok && cl.Iat <= at {
		return Claims{}, ErrRevoked
	}
	if c.revoked[cl.Fam] {
		return Claims{}, ErrRevoked
	}
	return cl, nil
}

// claimsOf reads the payload fields. Every token needs sub, typ, aud, fam, iat and exp; refresh
// tokens also need id. A token whose iat is after its exp is malformed.
func claimsOf(p map[string]string) (Claims, error) {
	var cl Claims
	var err error
	if cl.Sub, err = field(p, "sub"); err != nil {
		return Claims{}, err
	}
	if cl.Typ, err = field(p, "typ"); err != nil {
		return Claims{}, err
	}
	if cl.Typ != "access" && cl.Typ != "refresh" {
		return Claims{}, ErrMalformed
	}
	if cl.Aud, err = field(p, "aud"); err != nil {
		return Claims{}, err
	}
	if cl.Fam, err = field(p, "fam"); err != nil {
		return Claims{}, err
	}
	if cl.Iat, err = numberField(p, "iat"); err != nil {
		return Claims{}, err
	}
	if cl.Exp, err = numberField(p, "exp"); err != nil {
		return Claims{}, err
	}
	if cl.Iat > cl.Exp {
		return Claims{}, ErrMalformed
	}
	if cl.Typ == "refresh" {
		if cl.ID, err = field(p, "id"); err != nil {
			return Claims{}, err
		}
	}
	return cl, nil
}
