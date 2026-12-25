// The token rules: the keys that sign tokens, the service a token must be for, and what the checker remembers
// between commands in one run.
package main

import (
	"errors"
	"strings"
)

var (
	ErrType     = errors.New("type")
	ErrAudience = errors.New("audience")
	ErrReused   = errors.New("reused")
	ErrRevoked  = errors.New("revoked")
	ErrCommand  = errors.New("command")
)

const (
	typAccess  = "access"
	typRefresh = "refresh"
	wantAlg    = "HS256"
)

// keyEntry is one signing key. A retired key still checks the tokens it signed before retireAt.
type keyEntry struct {
	key      Key
	retired  bool
	retireAt uint64
}

// famID names one refresh token: its family and its id within the family.
type famID struct{ fam, id string }

// Checker is the state of one run: the keys, the service name, the logouts and the refresh tokens spent.
type Checker struct {
	service string
	keys    map[string]keyEntry
	logout  map[string]uint64 // subject -> NOW of its latest logout
	revoked map[string]bool   // family -> revoked
	used    map[famID]bool    // refresh tokens already spent
}

func NewChecker() *Checker {
	return &Checker{
		service: "main",
		keys:    map[string]keyEntry{},
		logout:  map[string]uint64{},
		revoked: map[string]bool{},
		used:    map[famID]bool{},
	}
}

// token holds the fields of a token whose signature and expiry have been checked.
type token struct {
	sub, typ, aud, fam, id string
	iat, exp               uint64
}

// errReply is the reply for a refused command or token: "err " followed by the error's message.
func errReply(err error) string { return "err " + err.Error() }

// validName reports whether s can be a key id, a service name or a subject in a command.
func validName(s string) bool { return s != "" && !strings.ContainsAny(s, ";=") }

// Do runs one command, already split into words. It returns the reply, or "" when the command has none.
func (c *Checker) Do(w []string) string {
	switch {
	case len(w) == 3 && w[0] == "key":
		if !c.setKey(w[1], w[2]) {
			return errReply(ErrCommand)
		}
		return ""
	case len(w) == 3 && w[0] == "retire" && validName(w[1]):
		at, err := number(w[2])
		if err != nil {
			return errReply(err)
		}
		return c.retire(w[1], at)
	case len(w) == 2 && w[0] == "service" && validName(w[1]):
		c.service = w[1]
		return ""
	case len(w) == 3 && w[0] == "logout" && validName(w[2]):
		now, err := number(w[1])
		if err != nil {
			return errReply(err)
		}
		if cur, ok := c.logout[w[2]]; !ok || now > cur {
			c.logout[w[2]] = now
		}
		return ""
	case len(w) == 3 && w[0] == "verify":
		now, err := number(w[1])
		if err != nil {
			return errReply(err)
		}
		return c.Verify(now, w[2])
	case len(w) == 3 && w[0] == "refresh":
		now, err := number(w[1])
		if err != nil {
			return errReply(err)
		}
		return c.Refresh(now, w[2])
	}
	return errReply(ErrCommand)
}

// setKey sets the secret of a key id, replacing any earlier secret and lifting its retirement.
// It reports false, and changes nothing, when the id or the secret is not usable.
func (c *Checker) setKey(kid, secret string) bool {
	if !validName(kid) {
		return false
	}
	k, ok := NewKey(secret)
	if !ok {
		return false
	}
	c.keys[kid] = keyEntry{key: k}
	return true
}

// retire stops a key for the tokens issued at or after at. Retiring again moves at.
func (c *Checker) retire(kid string, at uint64) string {
	e, ok := c.keys[kid]
	if !ok {
		return errReply(ErrUnknown)
	}
	e.retired = true
	e.retireAt = at
	c.keys[kid] = e
	return ""
}

// Verify checks an access token and returns "ok SUBJECT".
func (c *Checker) Verify(now uint64, raw string) string {
	tok, err := c.open(now, raw)
	if err == nil && tok.typ != typAccess {
		err = ErrType
	}
	if err == nil && tok.aud != c.service {
		err = ErrAudience
	}
	if err != nil {
		return errReply(err)
	}
	return "ok " + tok.sub
}

// Refresh spends a refresh token and returns "ok SUBJECT FAMILY". Spending a token twice revokes its family.
func (c *Checker) Refresh(now uint64, raw string) string {
	tok, err := c.open(now, raw)
	if err == nil && tok.typ != typRefresh {
		err = ErrType
	}
	if err == nil && tok.aud != c.service {
		err = ErrAudience
	}
	if err != nil {
		return errReply(err)
	}
	spent := famID{tok.fam, tok.id}
	if c.used[spent] {
		c.revoked[tok.fam] = true
		return errReply(ErrReused)
	}
	c.used[spent] = true
	return "ok " + tok.sub + " " + tok.fam
}

// open checks everything about a token that does not depend on what it is for: its shape, its key,
// its signature, its expiry, and whether its subject or family has been revoked. It does not spend anything.
func (c *Checker) open(now uint64, raw string) (token, error) {
	var tok token
	parts := strings.Split(raw, ".")
	if len(parts) != 3 {
		return tok, ErrMalformed
	}
	if _, err := decode(parts[2]); err != nil {
		return tok, err
	}
	header, err := decodeFields(parts[0])
	if err != nil {
		return tok, err
	}
	payload, err := decodeFields(parts[1])
	if err != nil {
		return tok, err
	}
	alg, err := field(header, "alg")
	if err != nil {
		return tok, err
	}
	kid, err := field(header, "kid")
	if err != nil {
		return tok, err
	}
	if tok.sub, err = field(payload, "sub"); err != nil {
		return tok, err
	}
	if tok.typ, err = field(payload, "typ"); err != nil {
		return tok, err
	}
	if tok.typ != typAccess && tok.typ != typRefresh {
		return tok, ErrMalformed
	}
	if tok.aud, err = field(payload, "aud"); err != nil {
		return tok, err
	}
	if tok.fam, err = field(payload, "fam"); err != nil {
		return tok, err
	}
	if tok.iat, err = numberField(payload, "iat"); err != nil {
		return tok, err
	}
	if tok.exp, err = numberField(payload, "exp"); err != nil {
		return tok, err
	}
	if tok.typ == typRefresh {
		if tok.id, err = field(payload, "id"); err != nil {
			return tok, err
		}
	}
	if tok.iat > tok.exp {
		return tok, ErrMalformed
	}
	if alg != wantAlg {
		return tok, ErrAlgorithm
	}
	e, ok := c.keys[kid]
	if !ok {
		return tok, ErrUnknown
	}
	if e.retired && tok.iat >= e.retireAt {
		return tok, ErrUnknown
	}
	if _, err := VerifyToken(e.key, now, raw); err != nil {
		return tok, err
	}
	if at, ok := c.logout[tok.sub]; ok && tok.iat <= at {
		return tok, ErrRevoked
	}
	if c.revoked[tok.fam] {
		return tok, ErrRevoked
	}
	return tok, nil
}
