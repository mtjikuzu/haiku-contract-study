package main

import (
	"errors"
	"strings"
)

// The checker's state and the rules for access and refresh tokens.

var (
	ErrAudience = errors.New("audience")
	ErrType     = errors.New("type")
	ErrReused   = errors.New("reused")
	ErrRevoked  = errors.New("revoked")
)

// keyEntry is a signing key. Once retired, tokens it signed with iat at or after retireAt are unknown.
type keyEntry struct {
	key      Key
	retired  bool
	retireAt uint64
}

// famID names a refresh token: its family and its id within the family.
type famID struct{ fam, id string }

// checker is what the commands build up: keys, the service name, logouts, revoked families and spent refresh tokens.
type checker struct {
	keys    map[string]keyEntry
	service string
	logouts map[string]uint64 // subject -> NOW of its latest logout
	revoked map[string]bool   // family -> revoked
	used    map[famID]bool    // refresh tokens that have been spent
}

func newChecker() *checker {
	return &checker{
		keys:    map[string]keyEntry{},
		service: "main",
		logouts: map[string]uint64{},
		revoked: map[string]bool{},
		used:    map[famID]bool{},
	}
}

// token holds the payload fields of a token whose structure is good.
type token struct {
	typ, sub, aud, fam, id string
	iat, exp               uint64
}

// setKey sets the secret of kid, replacing any old secret and lifting a retirement.
func (c *checker) setKey(kid, secret string) bool {
	k, ok := NewKey(secret)
	if !ok || kid == "" {
		return false
	}
	c.keys[kid] = keyEntry{key: k}
	return true
}

// retire stops kid for tokens issued at or after at. Retiring again moves at.
func (c *checker) retire(kid string, at uint64) string {
	ke, ok := c.keys[kid]
	if !ok {
		return "err unknown"
	}
	ke.retired = true
	ke.retireAt = at
	c.keys[kid] = ke
	return ""
}

// logout revokes the subject's tokens issued at or before now. The latest logout counts.
func (c *checker) logout(now uint64, subject string) {
	if old, ok := c.logouts[subject]; !ok || now > old {
		c.logouts[subject] = now
	}
}

func (c *checker) verify(now uint64, raw string) string {
	t, err := c.open(now, raw, "access")
	if err != nil {
		return "err " + err.Error()
	}
	return "ok " + t.sub
}

func (c *checker) refresh(now uint64, raw string) string {
	t, err := c.open(now, raw, "refresh")
	if err != nil {
		return "err " + err.Error()
	}
	spent := famID{t.fam, t.id}
	if c.used[spent] {
		// Someone has copied this refresh token: the whole login is cut off.
		c.revoked[t.fam] = true
		return "err " + ErrReused.Error()
	}
	c.used[spent] = true
	return "ok " + t.sub + " " + t.fam
}

// open checks a token of the wanted type at time now. It returns its payload only if every check passes.
// It changes nothing, so a refused token is not used up.
func (c *checker) open(now uint64, raw, want string) (token, error) {
	kid, signed, tag, t, err := parseToken(raw)
	if err != nil {
		return token{}, err
	}
	ke, ok := c.keys[kid]
	if !ok {
		return token{}, ErrUnknown
	}
	if len(tag) != 32 || !MacOK(ke.key, signed, tag) {
		return token{}, ErrSignature
	}
	if ke.retired && t.iat >= ke.retireAt {
		return token{}, ErrUnknown
	}
	if t.aud != c.service {
		return token{}, ErrAudience
	}
	if t.typ != want {
		return token{}, ErrType
	}
	if t.exp <= now {
		return token{}, ErrExpired
	}
	if at, ok := c.logouts[t.sub]; ok && t.iat <= at {
		return token{}, ErrRevoked
	}
	if c.revoked[t.fam] {
		return token{}, ErrRevoked
	}
	return t, nil
}

// parseToken splits and reads a token: header.payload.tag. It returns the key id, the signed text,
// the tag and the payload. It does not check the signature.
func parseToken(raw string) (kid, signed string, tag []byte, t token, err error) {
	parts := strings.Split(raw, ".")
	if len(parts) != 3 {
		return "", "", nil, token{}, ErrMalformed
	}
	header, err := decodeFields(parts[0])
	if err != nil {
		return "", "", nil, token{}, err
	}
	payload, err := decodeFields(parts[1])
	if err != nil {
		return "", "", nil, token{}, err
	}
	tag, err = decode(parts[2])
	if err != nil {
		return "", "", nil, token{}, err
	}
	alg, err := field(header, "alg")
	if err != nil {
		return "", "", nil, token{}, err
	}
	kid, err = field(header, "kid")
	if err != nil {
		return "", "", nil, token{}, err
	}
	if alg != "HS256" {
		return "", "", nil, token{}, ErrAlgorithm
	}
	if t.typ, err = field(payload, "typ"); err != nil {
		return "", "", nil, token{}, err
	}
	if t.typ != "access" && t.typ != "refresh" {
		return "", "", nil, token{}, ErrMalformed
	}
	if t.sub, err = field(payload, "sub"); err != nil {
		return "", "", nil, token{}, err
	}
	if t.aud, err = field(payload, "aud"); err != nil {
		return "", "", nil, token{}, err
	}
	if t.fam, err = field(payload, "fam"); err != nil {
		return "", "", nil, token{}, err
	}
	if t.iat, err = numberField(payload, "iat"); err != nil {
		return "", "", nil, token{}, err
	}
	if t.exp, err = numberField(payload, "exp"); err != nil {
		return "", "", nil, token{}, err
	}
	if t.iat > t.exp {
		return "", "", nil, token{}, ErrMalformed
	}
	if t.typ == "refresh" {
		if t.id, err = field(payload, "id"); err != nil {
			return "", "", nil, token{}, err
		}
	}
	return kid, parts[0] + "." + parts[1], tag, t, nil
}
