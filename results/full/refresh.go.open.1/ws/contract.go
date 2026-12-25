package main

import (
	"crypto/hmac"
	"crypto/sha256"
	"errors"
	"strings"
)

// The contract of the token checker: what a key is, what the checker remembers, and what a verified token promises.

var (
	ErrMalformed = errors.New("malformed")
	ErrAlgorithm = errors.New("algorithm")
	ErrSignature = errors.New("signature")
	ErrExpired   = errors.New("expired")
	ErrEarly     = errors.New("early")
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

// Claims are the promises in a verified token's payload.
type Claims struct {
	Sub string // whose token it is
	Typ string // "access" or "refresh"
	Iat uint64 // when it was issued
	Exp uint64 // when it stops being good
	Aud string // the service it is for
	Fam string // the login it belongs to
	ID  string // refresh tokens only: identifies the token within its family
}

// famID identifies one refresh token within its family.
type famID struct{ fam, id string }

// State is everything the checker remembers between commands.
type State struct {
	service  string
	keys     map[string]Key    // KID -> secret
	retireAt map[string]uint64 // KID -> AT, for retired keys
	logoutAt map[string]uint64 // subject -> NOW of the latest logout
	revoked  map[string]bool   // families that are revoked
	used     map[famID]bool    // refresh tokens already spent
}

func NewState() *State {
	return &State{
		service:  "main",
		keys:     map[string]Key{},
		retireAt: map[string]uint64{},
		logoutAt: map[string]uint64{},
		revoked:  map[string]bool{},
		used:     map[famID]bool{},
	}
}

// SetKey sets the secret of kid and lifts any retirement of it.
func (st *State) SetKey(kid string, k Key) {
	st.keys[kid] = k
	delete(st.retireAt, kid)
}

// Retire makes tokens signed by kid with an iat of at or later than at unknown.
func (st *State) Retire(kid string, at uint64) {
	st.retireAt[kid] = at
}

// Logout revokes the tokens of sub issued at or before now. A later logout only moves the line later.
func (st *State) Logout(now uint64, sub string) {
	if old, ok := st.logoutAt[sub]; !ok || now > old {
		st.logoutAt[sub] = now
	}
}

// SetService says which service this checker is for.
func (st *State) SetService(name string) {
	st.service = name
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

// VerifyToken checks a token header.payload.tag of type typ at time now, without spending it.
// Whatever it returns has not expired and is not revoked.
func (st *State) VerifyToken(now uint64, typ string, token string) (claims Claims, err error) {
	defer func() {
		if err == nil && claims.Exp <= now {
			panic("VerifyToken: must not return an expired token")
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
	kid, err := text(header, "kid")
	if err != nil {
		return Claims{}, err
	}
	c, err := parseClaims(payload)
	if err != nil {
		return Claims{}, err
	}
	key, ok := st.keys[kid]
	if !ok {
		return Claims{}, ErrUnknown
	}
	if at, retired := st.retireAt[kid]; retired && c.Iat >= at {
		return Claims{}, ErrUnknown
	}
	if len(tag) != 32 || !MacOK(key, parts[0]+"."+parts[1], tag) {
		return Claims{}, ErrSignature
	}
	if c.Aud != st.service {
		return Claims{}, ErrAudience
	}
	if c.Typ != typ {
		return Claims{}, ErrType
	}
	if c.Exp <= now {
		return Claims{}, ErrExpired
	}
	if at, ok := st.logoutAt[c.Sub]; ok && c.Iat <= at {
		return Claims{}, ErrRevoked
	}
	if st.revoked[c.Fam] {
		return Claims{}, ErrRevoked
	}
	return c, nil
}

// Refresh checks a refresh token and spends it. Each refresh token works once. A second use of
// the same token revokes its whole family.
func (st *State) Refresh(now uint64, token string) (Claims, error) {
	c, err := st.VerifyToken(now, "refresh", token)
	if err != nil {
		return Claims{}, err
	}
	use := famID{c.Fam, c.ID}
	if st.used[use] {
		st.revoked[c.Fam] = true
		return Claims{}, ErrReused
	}
	st.used[use] = true
	return c, nil
}

// parseClaims reads the payload fields every token has, plus id for refresh tokens.
func parseClaims(p map[string]string) (Claims, error) {
	var c Claims
	var err error
	if c.Sub, err = text(p, "sub"); err != nil {
		return Claims{}, err
	}
	if c.Typ, err = field(p, "typ"); err != nil {
		return Claims{}, err
	}
	if c.Typ != "access" && c.Typ != "refresh" {
		return Claims{}, ErrMalformed
	}
	if c.Iat, err = numberField(p, "iat"); err != nil {
		return Claims{}, err
	}
	if c.Exp, err = numberField(p, "exp"); err != nil {
		return Claims{}, err
	}
	if c.Iat > c.Exp {
		return Claims{}, ErrMalformed
	}
	if c.Aud, err = text(p, "aud"); err != nil {
		return Claims{}, err
	}
	if c.Fam, err = text(p, "fam"); err != nil {
		return Claims{}, err
	}
	if c.Typ == "refresh" {
		if c.ID, err = text(p, "id"); err != nil {
			return Claims{}, err
		}
	}
	return c, nil
}
