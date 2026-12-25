package main

import (
	"crypto/hmac"
	"crypto/sha256"
	"errors"
	"strings"
)

// The contract of the token checker: what a key is, what a token says about itself, and what
// the checker remembers between commands.

var (
	ErrMalformed = errors.New("malformed")
	ErrAlgorithm = errors.New("algorithm")
	ErrSignature = errors.New("signature")
	ErrExpired   = errors.New("expired")
	ErrUnknown   = errors.New("unknown")
	ErrType      = errors.New("type")
	ErrAudience  = errors.New("audience")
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

// Claims are the payload fields of a token that has a valid signature and a known shape.
type Claims struct {
	Sub string
	Typ string // "access" or "refresh"
	Aud string
	Fam string
	ID  string // refresh tokens only
	Iat uint64
	Exp uint64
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

// rawToken is a token split into its parts, before anything is trusted.
type rawToken struct {
	alg     string
	kid     string
	signed  string // header.payload, the text the tag covers
	payload map[string]string
	tag     []byte
}

func splitToken(token string) (rawToken, error) {
	parts := strings.Split(token, ".")
	if len(parts) != 3 {
		return rawToken{}, ErrMalformed
	}
	header, err := decodeFields(parts[0])
	if err != nil {
		return rawToken{}, err
	}
	payload, err := decodeFields(parts[1])
	if err != nil {
		return rawToken{}, err
	}
	tag, err := decode(parts[2])
	if err != nil {
		return rawToken{}, err
	}
	alg, err := field(header, "alg")
	if err != nil {
		return rawToken{}, err
	}
	kid, err := field(header, "kid")
	if err != nil {
		return rawToken{}, err
	}
	return rawToken{alg: alg, kid: kid, signed: parts[0] + "." + parts[1], payload: payload, tag: tag}, nil
}

// claimsOf reads the payload fields. A missing or empty text field, a bad number, an unknown
// typ, or an iat after exp is malformed. Only refresh tokens need an id.
func claimsOf(m map[string]string) (Claims, error) {
	var c Claims
	var err error
	if c.Sub, err = text(m, "sub"); err != nil {
		return Claims{}, err
	}
	if c.Typ, err = text(m, "typ"); err != nil {
		return Claims{}, err
	}
	if c.Aud, err = text(m, "aud"); err != nil {
		return Claims{}, err
	}
	if c.Fam, err = text(m, "fam"); err != nil {
		return Claims{}, err
	}
	if c.Iat, err = numberField(m, "iat"); err != nil {
		return Claims{}, err
	}
	if c.Exp, err = numberField(m, "exp"); err != nil {
		return Claims{}, err
	}
	if c.Iat > c.Exp {
		return Claims{}, ErrMalformed
	}
	switch c.Typ {
	case "access":
	case "refresh":
		if c.ID, err = text(m, "id"); err != nil {
			return Claims{}, err
		}
	default:
		return Claims{}, ErrMalformed
	}
	return c, nil
}
