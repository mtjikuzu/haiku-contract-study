package main

import (
	"crypto/hmac"
	"crypto/sha256"
	"encoding/base64"
	"errors"
	"strconv"
	"strings"
)

// The contract of the token checker: what a key is, what a token looks like, and what a verified token promises.

var (
	ErrMalformed = errors.New("malformed")
	ErrAlgorithm = errors.New("algorithm")
	ErrSignature = errors.New("signature")
	ErrExpired   = errors.New("expired")
	ErrEarly     = errors.New("early")
	ErrUnknown   = errors.New("unknown")
	ErrType      = errors.New("type")
	ErrAudience  = errors.New("audience")
	ErrReused    = errors.New("reused")
	ErrRevoked   = errors.New("revoked")
)

// Key is a signing key: at least 16 bytes. Make one with NewKey.
type Key struct{ s string }

func NewKey(s string) (Key, bool) {
	if len(s) < 16 {
		return Key{}, false
	}
	return Key{s}, true
}

// Claims are the payload fields of a token. ID is set for refresh tokens only.
type Claims struct {
	Typ string // "access" or "refresh"
	Sub string // the subject
	Aud string // the service the token is for
	Fam string // the login the token belongs to
	ID  string
	Iat uint64
	Exp uint64
}

// Token is a well-formed HS256 token whose signature has not been checked yet.
type Token struct {
	Kid    string
	Claims Claims
	signed string // header.payload, the data the tag covers
	tag    []byte
}

// ParseToken checks the shape of a token: its parts, its algorithm, its fields and its times. It does not
// look up the key, and does not check the signature.
func ParseToken(s string) (Token, error) {
	parts := strings.Split(s, ".")
	if len(parts) != 3 {
		return Token{}, ErrMalformed
	}
	header, err := decodeFields(parts[0])
	if err != nil {
		return Token{}, err
	}
	payload, err := decodeFields(parts[1])
	if err != nil {
		return Token{}, err
	}
	tag, err := decode(parts[2])
	if err != nil {
		return Token{}, err
	}
	alg, err := field(header, "alg")
	if err != nil {
		return Token{}, err
	}
	if alg != "HS256" {
		return Token{}, ErrAlgorithm
	}
	kid, err := field(header, "kid")
	if err != nil {
		return Token{}, err
	}
	var c Claims
	if c.Typ, err = field(payload, "typ"); err != nil {
		return Token{}, err
	}
	if c.Typ != "access" && c.Typ != "refresh" {
		return Token{}, ErrMalformed
	}
	if c.Sub, err = field(payload, "sub"); err != nil {
		return Token{}, err
	}
	if c.Aud, err = field(payload, "aud"); err != nil {
		return Token{}, err
	}
	if c.Fam, err = field(payload, "fam"); err != nil {
		return Token{}, err
	}
	if c.Iat, err = numberField(payload, "iat"); err != nil {
		return Token{}, err
	}
	if c.Exp, err = numberField(payload, "exp"); err != nil {
		return Token{}, err
	}
	if c.Iat > c.Exp {
		return Token{}, ErrMalformed
	}
	if c.Typ == "refresh" {
		if c.ID, err = field(payload, "id"); err != nil {
			return Token{}, err
		}
	}
	if len(tag) != 32 {
		return Token{}, ErrSignature
	}
	return Token{Kid: kid, Claims: c, signed: parts[0] + "." + parts[1], tag: tag}, nil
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

// number reads a decimal number. Commands use it too, so it is not only for tokens.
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
