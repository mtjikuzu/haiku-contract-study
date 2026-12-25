// Token format: header.payload.tag, each part unpadded base64url. Header and payload are `name=value`
// pairs joined by `;`. This file only checks the shape of a token; the checker decides what it means.
package main

import (
	"encoding/base64"
	"strconv"
	"strings"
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

// parsed is a token whose shape is sound: every field it needs is present and well formed.
type parsed struct {
	signed string // header.payload, the bytes the tag covers
	tag    []byte
	alg    string
	claims Claims
}

// parseToken checks the shape of a token and reads its fields. It does not check the algorithm,
// the key, the signature or any time.
func parseToken(token string) (parsed, error) {
	parts := strings.Split(token, ".")
	if len(parts) != 3 {
		return parsed{}, ErrMalformed
	}
	header, err := decodeFields(parts[0])
	if err != nil {
		return parsed{}, err
	}
	payload, err := decodeFields(parts[1])
	if err != nil {
		return parsed{}, err
	}
	tag, err := decode(parts[2])
	if err != nil {
		return parsed{}, err
	}
	alg, err := field(header, "alg")
	if err != nil {
		return parsed{}, err
	}
	kid, err := field(header, "kid")
	if err != nil {
		return parsed{}, err
	}
	var c Claims
	c.Kid = kid
	if c.Typ, err = field(payload, "typ"); err != nil {
		return parsed{}, err
	}
	if c.Typ != "access" && c.Typ != "refresh" {
		return parsed{}, ErrMalformed
	}
	if c.Sub, err = field(payload, "sub"); err != nil {
		return parsed{}, err
	}
	if c.Aud, err = field(payload, "aud"); err != nil {
		return parsed{}, err
	}
	if c.Fam, err = field(payload, "fam"); err != nil {
		return parsed{}, err
	}
	if c.Iat, err = numberField(payload, "iat"); err != nil {
		return parsed{}, err
	}
	if c.Exp, err = numberField(payload, "exp"); err != nil {
		return parsed{}, err
	}
	if c.Iat > c.Exp {
		return parsed{}, ErrMalformed
	}
	if c.Typ == "refresh" {
		if c.ID, err = field(payload, "id"); err != nil {
			return parsed{}, err
		}
	}
	return parsed{
		signed: parts[0] + "." + parts[1],
		tag:    tag,
		alg:    alg,
		claims: c,
	}, nil
}
