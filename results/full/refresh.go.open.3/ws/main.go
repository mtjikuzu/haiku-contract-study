// The token checker's command loop: one command per stdin line, one reply per question.
package main

import (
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

// text is a field that must be present and not empty.
func text(m map[string]string, name string) (string, error) {
	v, err := field(m, name)
	if err != nil {
		return "", err
	}
	if v == "" {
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

// command runs one line. It returns the reply, and false when the command has no reply.
func (c *Checker) command(line string) (string, bool) {
	w := strings.Split(line, " ")
	switch {
	case len(w) == 3 && w[0] == "key":
		k, ok := NewKey(w[2])
		if !ok || w[1] == "" {
			return "err command", true
		}
		c.SetKey(w[1], k)
		return "", false
	case len(w) == 3 && w[0] == "retire":
		at, err := number(w[2])
		if err != nil || w[1] == "" {
			return "err command", true
		}
		if !c.Retire(w[1], at) {
			return "err " + ErrUnknown.Error(), true
		}
		return "", false
	case len(w) == 3 && w[0] == "logout":
		now, err := number(w[1])
		if err != nil || w[2] == "" {
			return "err command", true
		}
		c.Logout(now, w[2])
		return "", false
	case len(w) == 2 && w[0] == "service" && w[1] != "":
		c.service = w[1]
		return "", false
	case len(w) == 3 && w[0] == "verify":
		now, err := number(w[1])
		if err != nil {
			return "err " + err.Error(), true
		}
		cl, err := c.Check(now, "access", w[2])
		if err != nil {
			return "err " + err.Error(), true
		}
		return "ok " + cl.Sub, true
	case len(w) == 3 && w[0] == "refresh":
		now, err := number(w[1])
		if err != nil {
			return "err " + err.Error(), true
		}
		return c.Refresh(now, w[2]), true
	default:
		return "err command", true
	}
}

func run(input string) string {
	c := NewChecker()
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if line == "" {
			continue
		}
		if reply, ok := c.command(line); ok {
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
