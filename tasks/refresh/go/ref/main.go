// The token checker's command loop: one command per stdin line, one reply per question.
package main

import (
	"encoding/base64"
	"errors"
	"fmt"
	"io"
	"os"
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

var (
	errType     = errors.New("type")
	errAudience = errors.New("audience")
	errRevoked  = errors.New("revoked")
	errReused   = errors.New("reused")
)

type signer struct {
	key     Key
	retired bool
	at      uint64
}

type service struct {
	keys    map[string]signer
	name    string
	used    map[[2]string]bool
	dead    map[string]bool
	logouts map[string]uint64
}

// check lets VerifyToken decide on the signature and the expiry, and adds the rules it does not know.
func (s *service) check(want, now, token string) (string, error) {
	n, err := number(now)
	if err != nil {
		return "", err
	}
	parts := strings.Split(token, ".")
	if len(parts) != 3 {
		return "", ErrMalformed
	}
	header, err := decodeFields(parts[0])
	if err != nil {
		return "", err
	}
	kid, err := field(header, "kid")
	if err != nil {
		return "", err
	}
	k, ok := s.keys[kid]
	if !ok {
		return "", ErrUnknown
	}
	claims, err := VerifyToken(k.key, n, token)
	if err != nil {
		return "", err
	}
	p, err := decodeFields(parts[1])
	if err != nil {
		return "", err
	}
	iat, err := numberField(p, "iat")
	if err != nil || iat > claims.Exp {
		return "", ErrMalformed
	}
	typ, fam := p["typ"], p["fam"]
	_, hasFam := p["fam"]
	aud, hasAud := p["aud"]
	id, hasID := p["id"]
	if !hasFam || !hasAud || (typ != "access" && typ != "refresh") || (typ == "refresh" && !hasID) {
		return "", ErrMalformed
	}
	if k.retired && iat >= k.at {
		return "", ErrUnknown
	}
	if typ != want {
		return "", errType
	}
	if aud != s.name {
		return "", errAudience
	}
	if out, ok := s.logouts[claims.Sub]; s.dead[fam] || ok && iat <= out {
		return "", errRevoked
	}
	if want == "access" {
		return "ok " + claims.Sub, nil
	}
	if s.used[[2]string{fam, id}] {
		s.dead[fam] = true
		return "", errReused
	}
	s.used[[2]string{fam, id}] = true
	return "ok " + claims.Sub + " " + fam, nil
}

func (s *service) command(w []string) (string, error) {
	bad := errors.New("command")
	switch {
	case len(w) == 3 && w[0] == "key":
		k, ok := NewKey(w[2])
		if !ok {
			return "", bad
		}
		s.keys[w[1]] = signer{key: k}
	case len(w) == 3 && w[0] == "retire":
		at, err := number(w[2])
		k, ok := s.keys[w[1]]
		if err != nil || !ok {
			return "", bad
		}
		k.retired, k.at = true, at
		s.keys[w[1]] = k
	case len(w) == 2 && w[0] == "service":
		s.name = w[1]
	case len(w) == 3 && w[0] == "logout":
		at, err := number(w[1])
		if err != nil {
			return "", bad
		}
		if at >= s.logouts[w[2]] {
			s.logouts[w[2]] = at
		}
	case len(w) == 3 && w[0] == "verify":
		return s.check("access", w[1], w[2])
	case len(w) == 3 && w[0] == "refresh":
		return s.check("refresh", w[1], w[2])
	default:
		return "", bad
	}
	return "", nil
}

func run(input string) string {
	s := &service{map[string]signer{}, "main", map[[2]string]bool{}, map[string]bool{}, map[string]uint64{}}
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if line == "" {
			continue
		}
		reply, err := s.command(strings.Split(line, " "))
		if err != nil {
			reply = "err " + err.Error()
		}
		if reply != "" {
			fmt.Fprintln(&out, reply)
		}
	}
	return out.String()
}

func main() {
	input, err := io.ReadAll(os.Stdin)
	if err != nil {
		os.Exit(1)
	}
	fmt.Print(run(string(input)))
}
