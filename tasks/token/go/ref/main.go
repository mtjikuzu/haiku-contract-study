// The token checker's command loop: one command per stdin line, one reply per question.
package main

import (
	"crypto/sha256"
	"encoding/base64"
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

func verify(keys map[string]Key, now, token string) string {
	n, err := number(now)
	if err != nil {
		return "err " + err.Error()
	}
	sub, err := check(keys, n, token)
	if err != nil {
		return "err " + err.Error()
	}
	return "ok " + sub
}

// check picks the key a token names and allows 60 seconds of clock drift.
func check(keys map[string]Key, now uint64, token string) (string, error) {
	parts := strings.Split(token, ".")
	if len(parts) != 3 {
		return "", ErrMalformed
	}
	header, err := decodeFields(parts[0])
	if err != nil {
		return "", err
	}
	if alg, err := field(header, "alg"); err != nil || alg != "HS256" {
		if err != nil {
			return "", err
		}
		return "", ErrAlgorithm
	}
	kid, err := field(header, "kid")
	if err != nil {
		return "", err
	}
	key, ok := keys[kid]
	if !ok {
		return "", ErrUnknown
	}
	claims, err := VerifyToken(key, now-min(now, 60), token)
	if err != nil {
		return "", err
	}
	payload, err := decodeFields(parts[1])
	if err != nil {
		return "", err
	}
	if _, has := payload["nbf"]; has {
		nbf, err := numberField(payload, "nbf")
		if err != nil {
			return "", err
		}
		if nbf > now && nbf-now > 60 {
			return "", ErrEarly
		}
	}
	return claims.Sub, nil
}

func run(input string) string {
	keys := map[string]Key{}
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		w := strings.Split(line, " ")
		switch {
		case line == "":
		case len(w) == 3 && w[0] == "key" && len(w[2]) >= 16:
			keys[w[1]], _ = NewKey(w[2])
		case len(w) == 3 && w[0] == "legacy-key":
			keys[w[1]], _ = NewKey(fmt.Sprintf("%x", sha256.Sum256([]byte(w[2]))))
		case len(w) == 3 && w[0] == "verify":
			fmt.Fprintln(&out, verify(keys, w[1], w[2]))
		default:
			fmt.Fprintln(&out, "err command")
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
