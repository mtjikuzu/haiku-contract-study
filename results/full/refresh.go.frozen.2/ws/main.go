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

// command runs one command, given as its words, and returns its reply, or "" if it has none.
func (c *checker) command(w []string) string {
	n := len(w)
	switch {
	case n == 3 && w[0] == "key" && w[1] != "":
		k, ok := NewKey(w[2])
		if !ok {
			break
		}
		c.keys[w[1]] = k
		delete(c.retired, w[1])
		return ""
	case n == 3 && w[0] == "retire" && w[1] != "":
		at, err := number(w[2])
		if err != nil {
			break
		}
		c.retired[w[1]] = at
		return ""
	case n == 3 && w[0] == "logout" && w[2] != "":
		now, err := number(w[1])
		if err != nil {
			break
		}
		// A later logout never undoes an earlier one.
		if cur, ok := c.logout[w[2]]; !ok || now > cur {
			c.logout[w[2]] = now
		}
		return ""
	case n == 2 && w[0] == "service" && w[1] != "":
		c.service = w[1]
		return ""
	case n == 3 && (w[0] == "verify" || w[0] == "refresh"):
		now, err := number(w[1])
		if err != nil {
			return "err " + err.Error()
		}
		if w[0] == "verify" {
			return c.verify(now, w[2])
		}
		return c.refresh(now, w[2])
	}
	return errCommand
}

func run(input string) string {
	c := newChecker()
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
