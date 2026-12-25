package main

import (
	"crypto/hmac"
	"crypto/sha256"
	"errors"
)

// The contract of the token checker: what a key is, and what a verified token promises.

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

// The two token types.
const (
	TypAccess  = "access"
	TypRefresh = "refresh"
)

// Key is a signing key: at least 16 bytes. Make one with NewKey.
type Key struct{ s string }

func NewKey(s string) (Key, bool) {
	if len(s) < 16 {
		return Key{}, false
	}
	return Key{s}, true
}

// Claims is a token payload that has passed every check. ID is set for refresh tokens only.
type Claims struct {
	Sub string
	Typ string
	Aud string
	Fam string
	ID  string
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
