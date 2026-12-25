package main

import "strings"

// famID names one refresh token: its login (family) and its id within that login.
type famID struct{ fam, id string }

// Checker is the state the commands build up: keys, retirements, logouts, revoked logins and used
// refresh tokens. The service starts as "main".
type Checker struct {
	service string
	keys    map[string]Key
	retired map[string]uint64 // kid -> AT: tokens it signed with iat >= AT are refused
	logouts map[string]uint64 // subject -> NOW: tokens for it with iat <= NOW are refused
	revoked map[string]bool   // family -> true once a refresh token of it was reused
	used    map[famID]bool    // refresh tokens that were good once
}

func NewChecker() *Checker {
	return &Checker{
		service: "main",
		keys:    map[string]Key{},
		retired: map[string]uint64{},
		logouts: map[string]uint64{},
		revoked: map[string]bool{},
		used:    map[famID]bool{},
	}
}

// SetKey sets the secret of kid, replacing any old one and lifting a retirement.
func (c *Checker) SetKey(kid string, k Key) {
	c.keys[kid] = k
	delete(c.retired, kid)
}

// Retire stops kid for tokens issued at AT or later. Retiring again moves AT. An unknown kid is
// ignored: a later SetKey would lift the retirement anyway.
func (c *Checker) Retire(kid string, at uint64) {
	if _, ok := c.keys[kid]; ok {
		c.retired[kid] = at
	}
}

// Logout ends every login of sub issued at NOW or earlier. A later logout never reopens one.
func (c *Checker) Logout(now uint64, sub string) {
	if old, ok := c.logouts[sub]; !ok || now > old {
		c.logouts[sub] = now
	}
}

// Check returns the claims of token if it is a good token of type want at time now. A good refresh
// token is used up: presenting it again reuses it and revokes its whole login. A refused token is
// not used up.
func (c *Checker) Check(now uint64, want string, token string) (claims Claims, err error) {
	defer func() {
		if err == nil && (claims.Exp <= now || claims.Typ != want) {
			panic("Check: must not return an expired or wrong-type token")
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
	key, ok := c.keys[kid]
	if !ok {
		return Claims{}, ErrUnknown
	}
	payload, err := decodeFields(parts[1])
	if err != nil {
		return Claims{}, err
	}
	tag, err := decode(parts[2])
	if err != nil {
		return Claims{}, err
	}
	if len(tag) != 32 || !MacOK(key, parts[0]+"."+parts[1], tag) {
		return Claims{}, ErrSignature
	}
	// From here on the payload is authentic.
	claims, err = claimsOf(payload)
	if err != nil {
		return Claims{}, err
	}
	if claims.Aud != c.service {
		return Claims{}, ErrAudience
	}
	if at, ok := c.retired[kid]; ok && claims.Iat >= at {
		return Claims{}, ErrUnknown
	}
	if claims.Exp <= now {
		return Claims{}, ErrExpired
	}
	if cut, ok := c.logouts[claims.Sub]; ok && claims.Iat <= cut {
		return Claims{}, ErrRevoked
	}
	if c.revoked[claims.Fam] {
		return Claims{}, ErrRevoked
	}
	if claims.Typ != want {
		return Claims{}, ErrType
	}
	if want == TypRefresh {
		id := famID{claims.Fam, claims.ID}
		if c.used[id] {
			c.revoked[claims.Fam] = true
			return Claims{}, ErrReused
		}
		c.used[id] = true
	}
	return claims, nil
}

// claimsOf reads the payload fields. A missing field, a bad number, an unknown type or an iat after
// exp is malformed.
func claimsOf(m map[string]string) (Claims, error) {
	var c Claims
	var err error
	for _, f := range []struct {
		name string
		dst  *string
	}{{"sub", &c.Sub}, {"typ", &c.Typ}, {"aud", &c.Aud}, {"fam", &c.Fam}} {
		if *f.dst, err = field(m, f.name); err != nil {
			return Claims{}, err
		}
	}
	if c.Iat, err = numberField(m, "iat"); err != nil {
		return Claims{}, err
	}
	if c.Exp, err = numberField(m, "exp"); err != nil {
		return Claims{}, err
	}
	switch c.Typ {
	case TypAccess:
	case TypRefresh:
		if c.ID, err = field(m, "id"); err != nil {
			return Claims{}, err
		}
	default:
		return Claims{}, ErrMalformed
	}
	if c.Iat > c.Exp {
		return Claims{}, ErrMalformed
	}
	return c, nil
}
