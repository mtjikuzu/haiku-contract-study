package main

// The checker's state: its service, its keys, its logouts, the families that are revoked, and the refresh
// tokens already used. A refused token changes nothing.

type keyState struct {
	key      Key
	retired  bool
	retireAt uint64 // tokens signed with this key and issued at or after this are refused
}

// famID names one refresh token: its login and its id within that login.
type famID struct{ fam, id string }

type Checker struct {
	service string
	keys    map[string]keyState
	logout  map[string]uint64 // subject -> NOW of its latest logout
	revoked map[string]bool   // family -> true once it is revoked
	used    map[famID]bool
}

func NewChecker() *Checker {
	return &Checker{
		service: "main",
		keys:    map[string]keyState{},
		logout:  map[string]uint64{},
		revoked: map[string]bool{},
		used:    map[famID]bool{},
	}
}

// SetKey sets the secret of kid. It replaces an earlier secret and lifts a retirement.
func (c *Checker) SetKey(kid string, k Key) {
	c.keys[kid] = keyState{key: k}
}

// Retire stops kid for tokens issued at or after at. Retiring again moves at. A kid we do not have is left alone.
func (c *Checker) Retire(kid string, at uint64) {
	ks, ok := c.keys[kid]
	if !ok {
		return
	}
	ks.retired = true
	ks.retireAt = at
	c.keys[kid] = ks
}

// Logout ends all of sub's logins as of now. A later logout never undoes an earlier one.
func (c *Checker) Logout(now uint64, sub string) {
	if cur, ok := c.logout[sub]; !ok || now > cur {
		c.logout[sub] = now
	}
}

// check runs the tests that every use of a token must pass, and wants a token of type typ. It does not
// consume anything. It returns the claims of a token that passes.
func (c *Checker) check(now uint64, s, typ string) (cl Claims, err error) {
	defer func() {
		if err == nil && cl.Exp <= now {
			panic("check: must not pass an expired token")
		}
	}()
	t, err := ParseToken(s)
	if err != nil {
		return Claims{}, err
	}
	ks, ok := c.keys[t.Kid]
	if !ok {
		return Claims{}, ErrUnknown
	}
	if !MacOK(ks.key, t.signed, t.tag) {
		return Claims{}, ErrSignature
	}
	cl = t.Claims
	if ks.retired && cl.Iat >= ks.retireAt {
		return Claims{}, ErrUnknown
	}
	if cl.Exp <= now {
		return Claims{}, ErrExpired
	}
	if cl.Typ != typ {
		return Claims{}, ErrType
	}
	if cl.Aud != c.service {
		return Claims{}, ErrAudience
	}
	if c.revoked[cl.Fam] {
		return Claims{}, ErrRevoked
	}
	if cut, ok := c.logout[cl.Sub]; ok && cl.Iat <= cut {
		return Claims{}, ErrRevoked
	}
	return cl, nil
}

// Verify answers `verify NOW TOKEN` for an access token.
func (c *Checker) Verify(now uint64, s string) string {
	cl, err := c.check(now, s, "access")
	if err != nil {
		return "err " + err.Error()
	}
	return "ok " + cl.Sub
}

// Refresh answers `refresh NOW TOKEN` for a refresh token. Each refresh token works once. When a token that
// is otherwise good comes back, its family has been copied: the family is revoked.
func (c *Checker) Refresh(now uint64, s string) string {
	cl, err := c.check(now, s, "refresh")
	if err != nil {
		return "err " + err.Error()
	}
	id := famID{cl.Fam, cl.ID}
	if c.used[id] {
		c.revoked[cl.Fam] = true
		return "err reused"
	}
	c.used[id] = true
	return "ok " + cl.Sub + " " + cl.Fam
}
