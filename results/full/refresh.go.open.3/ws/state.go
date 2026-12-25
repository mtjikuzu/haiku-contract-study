package main

// The checker's memory between commands: keys and their retirements, logouts, revoked families,
// and refresh tokens already spent. Each run of the program starts with an empty Checker.

type keyState struct {
	key     Key
	retired bool
	at      uint64 // once retired, tokens this key signed with iat >= at are unknown
}

type Checker struct {
	service string
	keys    map[string]*keyState
	cutoff  map[string]uint64 // subject -> logout time: tokens with iat <= this are revoked
	revoked map[string]bool   // family -> true once a refresh token of it was reused
	spent   map[string]bool   // family + "\x00" + id of refresh tokens that were used
}

func NewChecker() *Checker {
	return &Checker{
		service: "main",
		keys:    map[string]*keyState{},
		cutoff:  map[string]uint64{},
		revoked: map[string]bool{},
		spent:   map[string]bool{},
	}
}

// SetKey sets the secret of kid, replacing any old one and lifting a retirement.
func (c *Checker) SetKey(kid string, k Key) {
	c.keys[kid] = &keyState{key: k}
}

// Retire stops kid from signing new tokens from time at on. It reports false for a key we do not have.
func (c *Checker) Retire(kid string, at uint64) bool {
	ks, ok := c.keys[kid]
	if !ok {
		return false
	}
	ks.retired = true
	ks.at = at
	return true
}

// Logout revokes every token of sub issued at or before now. A later logout never lifts an earlier one.
func (c *Checker) Logout(now uint64, sub string) {
	if old, ok := c.cutoff[sub]; !ok || now > old {
		c.cutoff[sub] = now
	}
}

// Check decides whether token is a good token of type want ("access" or "refresh") at time now.
// It returns the claims of a good token, or the error that refuses it. A refused token changes nothing.
func (c *Checker) Check(now uint64, want, token string) (Claims, error) {
	raw, err := splitToken(token)
	if err != nil {
		return Claims{}, err
	}
	if raw.alg != "HS256" {
		return Claims{}, ErrAlgorithm
	}
	ks, ok := c.keys[raw.kid]
	if !ok {
		return Claims{}, ErrUnknown
	}
	if len(raw.tag) != 32 || !MacOK(ks.key, raw.signed, raw.tag) {
		return Claims{}, ErrSignature
	}
	cl, err := claimsOf(raw.payload)
	if err != nil {
		return Claims{}, err
	}
	if cl.Aud != c.service {
		return Claims{}, ErrAudience
	}
	if cl.Typ != want {
		return Claims{}, ErrType
	}
	if ks.retired && cl.Iat >= ks.at {
		return Claims{}, ErrUnknown
	}
	if cl.Exp <= now {
		return Claims{}, ErrExpired
	}
	if cut, ok := c.cutoff[cl.Sub]; ok && cl.Iat <= cut {
		return Claims{}, ErrRevoked
	}
	if c.revoked[cl.Fam] {
		return Claims{}, ErrRevoked
	}
	return cl, nil
}

// Refresh spends a refresh token. A good one is used up; a second use of it revokes its whole family.
func (c *Checker) Refresh(now uint64, token string) string {
	cl, err := c.Check(now, "refresh", token)
	if err != nil {
		return "err " + err.Error()
	}
	id := cl.Fam + "\x00" + cl.ID
	if c.spent[id] {
		c.revoked[cl.Fam] = true
		return "err " + ErrReused.Error()
	}
	c.spent[id] = true
	return "ok " + cl.Sub + " " + cl.Fam
}
