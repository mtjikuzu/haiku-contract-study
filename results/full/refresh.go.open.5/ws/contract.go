package main

import (
	"crypto/hmac"
	"crypto/sha256"
	"errors"
	"strings"
)

// The contract of the token checker: what a key is, what the checker remembers, and what a
// verified token promises.

var (
	ErrMalformed = errors.New("malformed")
	ErrAlgorithm = errors.New("algorithm")
	ErrSignature = errors.New("signature")
	ErrExpired   = errors.New("expired")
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

// Claims are the payload fields of a token that has passed every check.
type Claims struct {
	Sub, Fam, Aud, Typ, ID string
	Iat, Exp               uint64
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
	key     Key
	retired bool
	at      uint64 // once retired, tokens with iat >= at are refused
}

type familyID struct{ fam, id string }

// Checker is everything the checker remembers between commands.
type Checker struct {
	keys    map[string]*keyState
	service string
	logouts map[string]uint64 // subject -> NOW of its latest logout
	revoked map[string]bool   // families that have been reused
	used    map[familyID]bool // refresh tokens already spent
}

func NewChecker() *Checker {
	return &Checker{
		keys:    map[string]*keyState{},
		service: "main",
		logouts: map[string]uint64{},
		revoked: map[string]bool{},
		used:    map[familyID]bool{},
	}
}

// SetKey sets the secret of kid, replacing any earlier one and lifting its retirement.
func (c *Checker) SetKey(kid string, k Key) {
	c.keys[kid] = &keyState{key: k}
}

// Retire stops kid for tokens issued at or after at. Retiring again moves at.
// A kid we do not have is left alone.
func (c *Checker) Retire(kid string, at uint64) {
	if ks, ok := c.keys[kid]; ok {
		ks.retired = true
		ks.at = at
	}
}

// SetService names the service this checker is for.
func (c *Checker) SetService(name string) {
	c.service = name
}

// Logout ends all of sub's logins: its tokens issued at or before now are revoked.
// A later logout never shortens an earlier one.
func (c *Checker) Logout(now uint64, sub string) {
	if at, ok := c.logouts[sub]; !ok || now > at {
		c.logouts[sub] = now
	}
}

// Check decides a token at time now. want is the type the caller accepts, "access" or "refresh".
// Whatever it returns is a valid token of that type that has not expired, except that a refresh
// token may still be spent: Refresh does that check.
func (c *Checker) Check(now uint64, token, want string) (claims Claims, err error) {
	defer func() {
		if err == nil && claims.Exp <= now {
			panic("Check: must not return an expired token")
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
	kid, err := nonEmptyField(header, "kid")
	if err != nil {
		return Claims{}, err
	}

	var cl Claims
	if cl.Sub, err = nonEmptyField(payload, "sub"); err != nil {
		return Claims{}, err
	}
	if cl.Fam, err = nonEmptyField(payload, "fam"); err != nil {
		return Claims{}, err
	}
	if cl.Aud, err = nonEmptyField(payload, "aud"); err != nil {
		return Claims{}, err
	}
	if cl.Typ, err = field(payload, "typ"); err != nil {
		return Claims{}, err
	}
	if cl.Typ != "access" && cl.Typ != "refresh" {
		return Claims{}, ErrMalformed
	}
	if cl.Iat, err = numberField(payload, "iat"); err != nil {
		return Claims{}, err
	}
	if cl.Exp, err = numberField(payload, "exp"); err != nil {
		return Claims{}, err
	}
	if cl.Iat > cl.Exp {
		return Claims{}, ErrMalformed
	}
	if cl.Typ == "refresh" {
		if cl.ID, err = nonEmptyField(payload, "id"); err != nil {
			return Claims{}, err
		}
	}

	ks, ok := c.keys[kid]
	if !ok {
		return Claims{}, ErrUnknown
	}
	if ks.retired && cl.Iat >= ks.at {
		return Claims{}, ErrUnknown
	}
	if len(tag) != 32 || !MacOK(ks.key, parts[0]+"."+parts[1], tag) {
		return Claims{}, ErrSignature
	}
	if cl.Typ != want {
		return Claims{}, ErrType
	}
	if cl.Aud != c.service {
		return Claims{}, ErrAudience
	}
	if cl.Exp <= now {
		return Claims{}, ErrExpired
	}
	if at, ok := c.logouts[cl.Sub]; ok && cl.Iat <= at {
		return Claims{}, ErrRevoked
	}
	if c.revoked[cl.Fam] {
		return Claims{}, ErrRevoked
	}
	return cl, nil
}

// Refresh spends a refresh token. A token that passes Check works once. If its id comes back in
// its family, the family is revoked for good.
func (c *Checker) Refresh(now uint64, token string) (Claims, error) {
	cl, err := c.Check(now, token, "refresh")
	if err != nil {
		return Claims{}, err
	}
	id := familyID{cl.Fam, cl.ID}
	if c.used[id] {
		c.revoked[cl.Fam] = true
		return Claims{}, ErrReused
	}
	c.used[id] = true
	return cl, nil
}
