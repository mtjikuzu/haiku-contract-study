package main

import (
	"encoding/base64"
	"errors"
	"strconv"
	"strings"
)

// The errors this checker adds to the ones in contract.go.
var (
	ErrAudience = errors.New("audience")
	ErrType     = errors.New("type")
	ErrRevoked  = errors.New("revoked")
	ErrReused   = errors.New("reused")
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

// A parsed token is well formed: its header and payload have the fields it must have.
// Its signature, key, audience, type and time are not checked yet.
type parsed struct {
	signed string // header.payload, the text the tag covers
	tag    []byte
	kid    string
	sub    string
	typ    string // "access" or "refresh"
	aud    string
	fam    string
	id     string // refresh tokens only
	iat    uint64
	exp    uint64
}

// parseToken checks the shape of header.payload.tag. It returns ErrMalformed, or ErrAlgorithm
// when the header names another algorithm.
func parseToken(token string) (parsed, error) {
	var p parsed
	parts := strings.Split(token, ".")
	if len(parts) != 3 {
		return p, ErrMalformed
	}
	header, err := decodeFields(parts[0])
	if err != nil {
		return p, err
	}
	payload, err := decodeFields(parts[1])
	if err != nil {
		return p, err
	}
	tag, err := decode(parts[2])
	if err != nil {
		return p, err
	}
	alg, err := field(header, "alg")
	if err != nil {
		return p, err
	}
	if alg != "HS256" {
		return p, ErrAlgorithm
	}
	if p.kid, err = field(header, "kid"); err != nil {
		return p, err
	}
	if p.sub, err = field(payload, "sub"); err != nil {
		return p, err
	}
	if p.typ, err = field(payload, "typ"); err != nil {
		return p, err
	}
	if p.aud, err = field(payload, "aud"); err != nil {
		return p, err
	}
	if p.fam, err = field(payload, "fam"); err != nil {
		return p, err
	}
	if p.exp, err = numberField(payload, "exp"); err != nil {
		return p, err
	}
	if p.iat, err = numberField(payload, "iat"); err != nil {
		return p, err
	}
	if p.iat > p.exp {
		return p, ErrMalformed
	}
	switch p.typ {
	case "access":
	case "refresh":
		if p.id, err = field(payload, "id"); err != nil {
			return p, err
		}
		if p.id == "" {
			return p, ErrMalformed
		}
	default:
		return p, ErrMalformed
	}
	p.signed = parts[0] + "." + parts[1]
	p.tag = tag
	return p, nil
}
