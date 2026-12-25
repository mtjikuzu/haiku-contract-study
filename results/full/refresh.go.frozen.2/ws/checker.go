package main

import (
	"errors"
	"strings"
)

// The errors beyond the contract's: the checks that depend on the payload's type, audience,
// family and reuse.
var (
	ErrType     = errors.New("type")
	ErrAudience = errors.New("audience")
	ErrReused   = errors.New("reused")
	ErrRevoked  = errors.New("revoked")
)

const errCommand = "err command"

// famID names one refresh token: its login (family) and its id within that login.
type famID struct{ fam, id string }

// checker holds the state of one run: the keys, the service this is, and what has been retired,
// logged out, spent or revoked.
type checker struct {
	keys    map[string]Key    // kid -> key
	retired map[string]uint64 // kid -> AT: tokens it signed with iat >= AT are unknown
	service string            // the aud a token must name to be accepted here
	logout  map[string]uint64 // subject -> NOW: its tokens with iat <= NOW are revoked
	revoked map[string]bool   // family -> true once it is revoked
	spent   map[famID]bool    // refresh tokens already used
}

func newChecker() *checker {
	return &checker{
		keys:    map[string]Key{},
		retired: map[string]uint64{},
		service: "main",
		logout:  map[string]uint64{},
		revoked: map[string]bool{},
		spent:   map[famID]bool{},
	}
}

// tokenFields is what a token says once it has passed every check.
type tokenFields struct {
	sub, fam, id string
}

// open checks a token at time now and that it is of type want ("access" or "refresh").
func (c *checker) open(now uint64, token, want string) (tokenFields, error) {
	parts := strings.Split(token, ".")
	if len(parts) != 3 {
		return tokenFields{}, ErrMalformed
	}
	header, err := decodeFields(parts[0])
	if err != nil {
		return tokenFields{}, err
	}
	kid, err := field(header, "kid")
	if err != nil {
		return tokenFields{}, err
	}
	key, ok := c.keys[kid]
	if !ok {
		return tokenFields{}, ErrUnknown
	}
	// Format, algorithm, signature and expiry, as the contract defines them.
	claims, err := VerifyToken(key, now, token)
	if err != nil {
		return tokenFields{}, err
	}
	payload, err := decodeFields(parts[1])
	if err != nil {
		return tokenFields{}, err
	}
	iat, err := numberField(payload, "iat")
	if err != nil {
		return tokenFields{}, err
	}
	if iat > claims.Exp {
		return tokenFields{}, ErrMalformed
	}
	typ, err := field(payload, "typ")
	if err != nil {
		return tokenFields{}, err
	}
	aud, err := field(payload, "aud")
	if err != nil {
		return tokenFields{}, err
	}
	fam, err := field(payload, "fam")
	if err != nil || fam == "" {
		return tokenFields{}, ErrMalformed
	}
	fields := tokenFields{sub: claims.Sub, fam: fam}
	switch typ {
	case "access":
	case "refresh":
		id, err := field(payload, "id")
		if err != nil || id == "" {
			return tokenFields{}, ErrMalformed
		}
		fields.id = id
	default:
		return tokenFields{}, ErrMalformed
	}
	if typ != want {
		return tokenFields{}, ErrType
	}
	if aud != c.service {
		return tokenFields{}, ErrAudience
	}
	if at, ok := c.retired[kid]; ok && iat >= at {
		return tokenFields{}, ErrUnknown
	}
	if cut, ok := c.logout[claims.Sub]; ok && iat <= cut {
		return tokenFields{}, ErrRevoked
	}
	if c.revoked[fam] {
		return tokenFields{}, ErrRevoked
	}
	return fields, nil
}

func (c *checker) verify(now uint64, token string) string {
	f, err := c.open(now, token, "access")
	if err != nil {
		return "err " + err.Error()
	}
	return "ok " + f.sub
}

func (c *checker) refresh(now uint64, token string) string {
	f, err := c.open(now, token, "refresh")
	if err != nil {
		return "err " + err.Error()
	}
	s := famID{f.fam, f.id}
	if c.spent[s] {
		// Nothing else is wrong with it, so someone copied it: the whole login is revoked.
		c.revoked[f.fam] = true
		return "err " + ErrReused.Error()
	}
	c.spent[s] = true
	return "ok " + f.sub + " " + f.fam
}
