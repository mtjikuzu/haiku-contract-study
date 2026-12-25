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

// errReply is the reply to a command that is not understood.
const errCommand = "err command"

// reply is what a verify or refresh answers: ok with the subject and family, or the error.
func reply(c Claims, err error, family bool) string {
	if err != nil {
		return "err " + err.Error()
	}
	if family {
		return "ok " + c.Sub + " " + c.Fam
	}
	return "ok " + c.Sub
}

// command runs one command, given as its words, and returns its reply. It returns "" when the
// command has no reply.
func (st *State) command(w []string) string {
	switch {
	case len(w) == 3 && w[0] == "key":
		k, ok := NewKey(w[2])
		if !ok || w[1] == "" {
			return errCommand
		}
		st.SetKey(w[1], k)
		return ""
	case len(w) == 2 && w[0] == "service" && w[1] != "":
		st.SetService(w[1])
		return ""
	case len(w) == 3 && w[0] == "retire":
		at, err := number(w[2])
		if err != nil || w[1] == "" {
			return errCommand
		}
		st.Retire(w[1], at)
		return ""
	case len(w) == 3 && w[0] == "logout":
		now, err := number(w[1])
		if err != nil || w[2] == "" {
			return errCommand
		}
		st.Logout(now, w[2])
		return ""
	case len(w) == 3 && w[0] == "verify":
		now, err := number(w[1])
		if err != nil {
			return "err " + err.Error()
		}
		c, err := st.VerifyToken(now, "access", w[2])
		return reply(c, err, false)
	case len(w) == 3 && w[0] == "refresh":
		now, err := number(w[1])
		if err != nil {
			return "err " + err.Error()
		}
		c, err := st.Refresh(now, w[2])
		return reply(c, err, true)
	}
	return errCommand
}

func run(input string) string {
	st := NewState()
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if line == "" {
			continue
		}
		if r := st.command(strings.Split(line, " ")); r != "" {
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
