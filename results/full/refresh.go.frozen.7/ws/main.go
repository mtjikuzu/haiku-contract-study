// The token checker's command loop: one command per stdin line, one reply per question.
package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

// command runs one split line and returns its reply, or "" when the command has none.
func (s *state) command(w []string) string {
	switch {
	case len(w) == 3 && w[0] == "key" && w[1] != "":
		k, ok := NewKey(w[2])
		if !ok {
			return "err command"
		}
		s.keys[w[1]] = signingKey{secret: k}
		return ""

	case len(w) == 2 && w[0] == "service" && w[1] != "":
		s.service = w[1]
		return ""

	case len(w) == 3 && w[0] == "verify":
		now, err := number(w[1])
		if err != nil {
			return "err " + err.Error()
		}
		t, err := s.check(now, w[2], "access")
		if err != nil {
			return "err " + err.Error()
		}
		return "ok " + t.sub

	case len(w) == 3 && w[0] == "refresh":
		now, err := number(w[1])
		if err != nil {
			return "err " + err.Error()
		}
		t, err := s.check(now, w[2], "refresh")
		if err != nil {
			return "err " + err.Error()
		}
		spent := famID{t.fam, t.id}
		if s.used[spent] {
			// Someone has copied this refresh token: the whole login is cut off.
			s.revoked[t.fam] = true
			return "err " + ErrReused.Error()
		}
		s.used[spent] = true
		return "ok " + t.sub + " " + t.fam

	case len(w) == 3 && w[0] == "retire":
		at, err := number(w[2])
		if err != nil {
			return "err command"
		}
		k, ok := s.keys[w[1]]
		if !ok {
			return "err " + ErrUnknown.Error()
		}
		k.retired, k.retiredAt = true, at
		s.keys[w[1]] = k
		return ""

	case len(w) == 3 && w[0] == "logout" && w[2] != "":
		now, err := number(w[1])
		if err != nil {
			return "err command"
		}
		// The latest logout counts: an older NOW never brings back tokens that were revoked.
		if at, ok := s.logoutAt[w[2]]; !ok || now > at {
			s.logoutAt[w[2]] = now
		}
		return ""
	}
	return "err command"
}

func run(input string) string {
	s := newState()
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if line == "" {
			continue
		}
		if reply := s.command(strings.Split(line, " ")); reply != "" {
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
