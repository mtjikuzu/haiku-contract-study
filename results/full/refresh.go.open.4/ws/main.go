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

// use checks token as a token of type want at time now, and gives the reply.
func (c *Checker) use(now, want, token string) string {
	n, err := number(now)
	if err != nil {
		return "err " + err.Error()
	}
	claims, err := c.Check(n, want, token)
	if err != nil {
		return "err " + err.Error()
	}
	if want == TypRefresh {
		return "ok " + claims.Sub + " " + claims.Fam
	}
	return "ok " + claims.Sub
}

// command runs one command, given as its words, and returns its reply. A command with no reply
// returns "".
func (c *Checker) command(w []string) string {
	switch {
	case len(w) == 3 && w[0] == "key" && w[1] != "":
		if k, ok := NewKey(w[2]); ok {
			c.SetKey(w[1], k)
			return ""
		}
	case len(w) == 2 && w[0] == "service" && w[1] != "":
		c.service = w[1]
		return ""
	case len(w) == 3 && w[0] == "retire" && w[1] != "":
		if at, err := number(w[2]); err == nil {
			c.Retire(w[1], at)
			return ""
		}
	case len(w) == 3 && w[0] == "logout":
		if now, err := number(w[1]); err == nil {
			c.Logout(now, w[2])
			return ""
		}
	case len(w) == 3 && w[0] == "verify":
		return c.use(w[1], TypAccess, w[2])
	case len(w) == 3 && w[0] == "refresh":
		return c.use(w[1], TypRefresh, w[2])
	}
	return "err command"
}

func run(input string) string {
	c := NewChecker()
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if line == "" {
			continue
		}
		if reply := c.command(strings.Split(line, " ")); reply != "" {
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
