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

// reply answers verify (refresh false) or refresh (refresh true).
func reply(c *Checker, now, token string, refresh bool) string {
	n, err := number(now)
	if err != nil {
		return "err " + err.Error()
	}
	if refresh {
		cl, err := c.Refresh(n, token)
		if err != nil {
			return "err " + err.Error()
		}
		return "ok " + cl.Sub + " " + cl.Fam
	}
	cl, err := c.Verify(n, token)
	if err != nil {
		return "err " + err.Error()
	}
	return "ok " + cl.Sub
}

// command runs one command line and returns its reply, or "" when the command has none.
func command(c *Checker, w []string) string {
	switch {
	case len(w) == 3 && w[0] == "key" && w[1] != "":
		key, ok := NewKey(w[2])
		if !ok {
			return "err command"
		}
		c.SetKey(w[1], key)
		return ""
	case len(w) == 3 && w[0] == "retire":
		at, err := number(w[2])
		if err != nil {
			return "err command"
		}
		if !c.Retire(w[1], at) {
			return "err unknown"
		}
		return ""
	case len(w) == 2 && w[0] == "service" && w[1] != "":
		c.Service = w[1]
		return ""
	case len(w) == 3 && w[0] == "logout":
		now, err := number(w[1])
		if err != nil {
			return "err command"
		}
		c.Logout(now, w[2])
		return ""
	case len(w) == 3 && w[0] == "verify":
		return reply(c, w[1], w[2], false)
	case len(w) == 3 && w[0] == "refresh":
		return reply(c, w[1], w[2], true)
	default:
		return "err command"
	}
}

func run(input string) string {
	c := NewChecker()
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if line == "" {
			continue
		}
		if r := command(c, strings.Split(line, " ")); r != "" {
			fmt.Fprintln(&out, r)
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
