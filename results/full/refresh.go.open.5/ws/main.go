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

// nonEmptyField is a field that must be present and not empty.
func nonEmptyField(m map[string]string, name string) (string, error) {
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

func verify(c *Checker, now, token string) string {
	n, err := number(now)
	if err != nil {
		return "err " + err.Error()
	}
	cl, err := c.Check(n, token, "access")
	if err != nil {
		return "err " + err.Error()
	}
	return "ok " + cl.Sub
}

func refresh(c *Checker, now, token string) string {
	n, err := number(now)
	if err != nil {
		return "err " + err.Error()
	}
	cl, err := c.Refresh(n, token)
	if err != nil {
		return "err " + err.Error()
	}
	return "ok " + cl.Sub + " " + cl.Fam
}

// command runs one line's words and returns its reply, or "" when the command has none.
func command(c *Checker, w []string) string {
	switch {
	case len(w) == 3 && w[0] == "key" && w[1] != "" && len(w[2]) >= 16:
		k, _ := NewKey(w[2])
		c.SetKey(w[1], k)
	case len(w) == 3 && w[0] == "retire" && w[1] != "":
		at, err := number(w[2])
		if err != nil {
			return "err command"
		}
		c.Retire(w[1], at)
	case len(w) == 2 && w[0] == "service" && w[1] != "":
		c.SetService(w[1])
	case len(w) == 3 && w[0] == "logout" && w[2] != "":
		now, err := number(w[1])
		if err != nil {
			return "err command"
		}
		c.Logout(now, w[2])
	case len(w) == 3 && w[0] == "verify":
		return verify(c, w[1], w[2])
	case len(w) == 3 && w[0] == "refresh":
		return refresh(c, w[1], w[2])
	default:
		return "err command"
	}
	return ""
}

func run(input string) string {
	c := NewChecker()
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if line == "" {
			continue
		}
		if reply := command(c, strings.Split(line, " ")); reply != "" {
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
