package main

import (
	"crypto/hmac"
	"crypto/sha256"
	"errors"
	"strings"
)

// The contract of the token checker: what a key is, and what a verified token promises.

var (
	ErrMalformed = errors.New("malformed")
	ErrAlgorithm = errors.New("algorithm")
	ErrSignature = errors.New("signature")
	ErrExpired   = errors.New("expired")
	ErrEarly     = errors.New("early")
	ErrUnknown   = errors.New("unknown")
)

// Key is a signing key: at least 16 bytes. Make one with NewKey.
type Key struct{ s string }

func NewKey(s string) (Key, bool) {
	if len(s) < 16 {
		return Key{}, false
	}
	return Key{s}, true
}

type Claims struct {
	Sub string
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

// VerifyToken checks a token header.payload.tag at time now. Whatever it returns has not expired.
func VerifyToken(key Key, now uint64, token string) (claims Claims, err error) {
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
	if len(tag) != 32 || !MacOK(key, parts[0]+"."+parts[1], tag) {
		return Claims{}, ErrSignature
	}
	exp, err := numberField(payload, "exp")
	if err != nil {
		return Claims{}, err
	}
	if exp <= now {
		return Claims{}, ErrExpired
	}
	sub, err := field(payload, "sub")
	if err != nil {
		return Claims{}, err
	}
	return Claims{Sub: sub, Exp: exp}, nil
}
