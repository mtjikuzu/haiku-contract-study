package main

import (
	"errors"
	"strings"
)

// The refusals that only the checker's own state can cause. The rest are in contract.go.
var (
	ErrType     = errors.New("type")
	ErrAudience = errors.New("audience")
	ErrRevoked  = errors.New("revoked")
	ErrReused   = errors.New("reused")
)

// keyEntry is one signing key. Once retired, tokens it signed with iat at or after at are unknown.
type keyEntry struct {
	key     Key
	retired bool
	at      uint64
}

// spent names a refresh token: its family and its id.
type spent struct{ fam, id string }

// checker is the state of one run: the keys, our service name, and what has been revoked or used.
type checker struct {
	service string
	keys    map[string]keyEntry
	logout  map[string]uint64 // subject -> NOW of its latest logout
	dead    map[string]bool   // families that are revoked
	used    map[spent]bool    // refresh tokens already exchanged
}

func newChecker() *checker {
	return &checker{
		service: "main",
		keys:    map[string]keyEntry{},
		logout:  map[string]uint64{},
		dead:    map[string]bool{},
		used:    map[spent]bool{},
	}
}

// fields is what a token says once its shape is right. It is not trusted until check passes.
type fields struct {
	kid, sub, typ, aud, fam, id string
	iat, exp                    uint64
}

func text(m map[string]string, name string) (string, error) {
	v, err := field(m, name)
	if err != nil {
		return "", err
	}
	if v == "" {
		return "", ErrMalformed
	}
	return v, nil
}

// parse checks the shape of a token: its parts, its required fields and their values.
// It does not check the signature, the key or the time.
func parse(token string) (fields, error) {
	var f fields
	parts := strings.Split(token, ".")
	if len(parts) != 3 {
		return f, ErrMalformed
	}
	header, err := decodeFields(parts[0])
	if err != nil {
		return f, err
	}
	payload, err := decodeFields(parts[1])
	if err != nil {
		return f, err
	}
	if _, err := decode(parts[2]); err != nil {
		return f, err
	}
	alg, err := field(header, "alg")
	if err != nil {
		return f, err
	}
	if alg != "HS256" {
		return f, ErrAlgorithm
	}
	if f.kid, err = text(header, "kid"); err != nil {
		return f, err
	}
	if f.sub, err = text(payload, "sub"); err != nil {
		return f, err
	}
	if f.exp, err = numberField(payload, "exp"); err != nil {
		return f, err
	}
	if f.iat, err = numberField(payload, "iat"); err != nil {
		return f, err
	}
	if f.typ, err = text(payload, "typ"); err != nil {
		return f, err
	}
	if f.typ != "access" && f.typ != "refresh" {
		return f, ErrMalformed
	}
	if f.aud, err = text(payload, "aud"); err != nil {
		return f, err
	}
	if f.fam, err = text(payload, "fam"); err != nil {
		return f, err
	}
	if f.typ == "refresh" {
		if f.id, err = text(payload, "id"); err != nil {
			return f, err
		}
	}
	if f.iat > f.exp {
		return f, ErrMalformed
	}
	return f, nil
}

// check decides whether token is a good token of type want, right now, for our service.
// A token that is refused is refused with the first reason found; nothing is recorded.
func (c *checker) check(now uint64, token, want string) (fields, error) {
	f, err := parse(token)
	if err != nil {
		return f, err
	}
	k, ok := c.keys[f.kid]
	if !ok || (k.retired && f.iat >= k.at) {
		return f, ErrUnknown
	}
	// Signature, algorithm and expiry, as contract.go defines them.
	if _, err := VerifyToken(k.key, now, token); err != nil {
		return f, err
	}
	if f.aud != c.service {
		return f, ErrAudience
	}
	if f.typ != want {
		return f, ErrType
	}
	if cut, ok := c.logout[f.sub]; ok && f.iat <= cut {
		return f, ErrRevoked
	}
	if c.dead[f.fam] {
		return f, ErrRevoked
	}
	return f, nil
}

func (c *checker) verify(now uint64, token string) string {
	f, err := c.check(now, token, "access")
	if err != nil {
		return "err " + err.Error()
	}
	return "ok " + f.sub
}

func (c *checker) refresh(now uint64, token string) string {
	f, err := c.check(now, token, "refresh")
	if err != nil {
		return "err " + err.Error()
	}
	s := spent{f.fam, f.id}
	if c.used[s] {
		// Someone holds a copy of a spent token: the whole login is cut off.
		c.dead[f.fam] = true
		return "err " + ErrReused.Error()
	}
	c.used[s] = true
	return "ok " + f.sub + " " + f.fam
}
