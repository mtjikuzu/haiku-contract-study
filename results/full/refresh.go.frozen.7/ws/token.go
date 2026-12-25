package main

import (
	"encoding/base64"
	"errors"
	"strconv"
	"strings"
)

var (
	ErrAudience = errors.New("audience")
	ErrType     = errors.New("type")
	ErrReused   = errors.New("reused")
	ErrRevoked  = errors.New("revoked")
)

// decode turns unpadded base64url into bytes.
func decode(s string) ([]byte, error) {
	b, err := base64.RawURLEncoding.Strict().DecodeString(s)
	if err != nil {
		return nil, ErrMalformed
	}
	return b, nil
}

// decodeFields turns `a=1;b=2` in base64url into a map. A name that appears twice is malformed.
func decodeFields(s string) (map[string]string, error) {
	b, err := decode(s)
	if err != nil {
		return nil, err
	}
	m := map[string]string{}
	for _, part := range strings.Split(string(b), ";") {
		kv := strings.Split(part, "=")
		if len(kv) != 2 {
			return nil, ErrMalformed
		}
		if _, dup := m[kv[0]]; dup {
			return nil, ErrMalformed
		}
		m[kv[0]] = kv[1]
	}
	return m, nil
}

func field(m map[string]string, name string) (string, error) {
	v, ok := m[name]
	if !ok {
		return "", ErrMalformed
	}
	return v, nil
}

func number(s string) (uint64, error) {
	n, err := strconv.ParseUint(s, 10, 64)
	if err != nil {
		return 0, ErrMalformed
	}
	return n, nil
}

func numberField(m map[string]string, name string) (uint64, error) {
	v, err := field(m, name)
	if err != nil {
		return 0, err
	}
	return number(v)
}

// signingKey is a key the checker knows by its kid. A retired key refuses tokens issued at or after retiredAt.
type signingKey struct {
	secret    Key
	retired   bool
	retiredAt uint64
}

// token is the payload of a token that has passed the checks in parse.
type token struct {
	typ, sub, fam, aud, id string
	iat, exp               uint64
}

// famID names one refresh token: its family and its id within that family.
type famID struct{ fam, id string }

// state is everything the commands change.
type state struct {
	service  string
	keys     map[string]signingKey
	logoutAt map[string]uint64 // subject -> the latest NOW given to logout
	revoked  map[string]bool   // families that have been revoked
	used     map[famID]bool    // refresh tokens that have been spent
}

func newState() *state {
	return &state{
		service:  "main",
		keys:     map[string]signingKey{},
		logoutAt: map[string]uint64{},
		revoked:  map[string]bool{},
		used:     map[famID]bool{},
	}
}

// payloadOf reads the fields every payload has, and id for refresh tokens.
func payloadOf(m map[string]string) (token, error) {
	var t token
	var err error
	if t.typ, err = field(m, "typ"); err != nil {
		return token{}, err
	}
	if t.typ != "access" && t.typ != "refresh" {
		return token{}, ErrMalformed
	}
	if t.sub, err = field(m, "sub"); err != nil {
		return token{}, err
	}
	if t.fam, err = field(m, "fam"); err != nil {
		return token{}, err
	}
	if t.aud, err = field(m, "aud"); err != nil {
		return token{}, err
	}
	if t.iat, err = numberField(m, "iat"); err != nil {
		return token{}, err
	}
	if t.exp, err = numberField(m, "exp"); err != nil {
		return token{}, err
	}
	if t.iat > t.exp {
		return token{}, ErrMalformed
	}
	if t.typ == "refresh" {
		if t.id, err = field(m, "id"); err != nil {
			return token{}, err
		}
	}
	return t, nil
}

// parse checks the shape of a token, its algorithm, its key and its signature, and reads its payload.
// It does not look at the time, the service, the type or any revocation.
func (s *state) parse(raw string) (token, error) {
	parts := strings.Split(raw, ".")
	if len(parts) != 3 {
		return token{}, ErrMalformed
	}
	header, err := decodeFields(parts[0])
	if err != nil {
		return token{}, err
	}
	body, err := decodeFields(parts[1])
	if err != nil {
		return token{}, err
	}
	tag, err := decode(parts[2])
	if err != nil {
		return token{}, err
	}
	alg, err := field(header, "alg")
	if err != nil {
		return token{}, err
	}
	if alg != "HS256" {
		return token{}, ErrAlgorithm
	}
	kid, err := field(header, "kid")
	if err != nil {
		return token{}, err
	}
	k, ok := s.keys[kid]
	if !ok {
		return token{}, ErrUnknown
	}
	t, err := payloadOf(body)
	if err != nil {
		return token{}, err
	}
	if k.retired && t.iat >= k.retiredAt {
		return token{}, ErrUnknown
	}
	if len(tag) != 32 || !MacOK(k.secret, parts[0]+"."+parts[1], tag) {
		return token{}, ErrSignature
	}
	return t, nil
}

// check is what verify and refresh share: the token is genuine, for this service, of the wanted type,
// not expired, and not revoked.
func (s *state) check(now uint64, raw, want string) (token, error) {
	t, err := s.parse(raw)
	if err != nil {
		return token{}, err
	}
	if t.aud != s.service {
		return token{}, ErrAudience
	}
	if now >= t.exp {
		return token{}, ErrExpired
	}
	if t.typ != want {
		return token{}, ErrType
	}
	if s.revoked[t.fam] {
		return token{}, ErrRevoked
	}
	if at, ok := s.logoutAt[t.sub]; ok && t.iat <= at {
		return token{}, ErrRevoked
	}
	return t, nil
}
