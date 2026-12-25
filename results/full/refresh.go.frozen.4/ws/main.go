// The token checker's command loop: one command per stdin line, one reply per question.
package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

// useKey names a refresh token: its family and its id.
type useKey struct{ fam, id string }

// state is everything the checker remembers between commands.
type state struct {
	keys    map[string]Key    // key id -> secret
	retired map[string]uint64 // key id -> AT: tokens it signed with iat >= AT are refused
	service string            // the service this checker speaks for
	logouts map[string]uint64 // subject -> NOW of the latest logout
	dead    map[string]bool   // families that were revoked after a reuse
	used    map[useKey]bool   // refresh tokens that were spent
}

func newState() *state {
	return &state{
		keys:    map[string]Key{},
		retired: map[string]uint64{},
		service: "main",
		logouts: map[string]uint64{},
		dead:    map[string]bool{},
		used:    map[useKey]bool{},
	}
}

// check runs the rules every token goes through, in the order below. It does not spend a
// refresh token; the caller does that once check has passed.
func (s *state) check(now uint64, want, token string) (parsed, error) {
	p, err := parseToken(token)
	if err != nil {
		return p, err
	}
	key, ok := s.keys[p.kid]
	if !ok {
		return p, ErrUnknown
	}
	if at, ok := s.retired[p.kid]; ok && p.iat >= at {
		return p, ErrUnknown
	}
	if len(p.tag) != 32 || !MacOK(key, p.signed, p.tag) {
		return p, ErrSignature
	}
	if p.aud != s.service {
		return p, ErrAudience
	}
	if p.typ != want {
		return p, ErrType
	}
	if p.exp <= now {
		return p, ErrExpired
	}
	if at, ok := s.logouts[p.sub]; ok && p.iat <= at {
		return p, ErrRevoked
	}
	if s.dead[p.fam] {
		return p, ErrRevoked
	}
	return p, nil
}

// refresh spends a refresh token. Reusing a spent one revokes its whole family, but only when
// nothing else is wrong with it.
func (s *state) refresh(now uint64, token string) string {
	p, err := s.check(now, "refresh", token)
	if err != nil {
		return "err " + err.Error()
	}
	k := useKey{p.fam, p.id}
	if s.used[k] {
		s.dead[p.fam] = true
		return "err " + ErrReused.Error()
	}
	s.used[k] = true
	return "ok " + p.sub + " " + p.fam
}

// command runs one line and writes its reply, if it has one, to out.
func (s *state) command(out *strings.Builder, line string) {
	if line == "" {
		return
	}
	w := strings.Split(line, " ")
	for _, word := range w {
		if word == "" {
			fmt.Fprintln(out, "err command")
			return
		}
	}
	switch {
	case len(w) == 3 && w[0] == "key":
		k, ok := NewKey(w[2])
		if !ok {
			fmt.Fprintln(out, "err command")
			return
		}
		s.keys[w[1]] = k
		delete(s.retired, w[1])
	case len(w) == 3 && w[0] == "retire":
		at, err := number(w[2])
		if err != nil {
			fmt.Fprintln(out, "err command")
			return
		}
		if _, ok := s.keys[w[1]]; !ok {
			fmt.Fprintln(out, "err unknown")
			return
		}
		s.retired[w[1]] = at
	case len(w) == 2 && w[0] == "service":
		s.service = w[1]
	case len(w) == 3 && w[0] == "logout":
		at, err := number(w[1])
		if err != nil {
			fmt.Fprintln(out, "err command")
			return
		}
		if cur, ok := s.logouts[w[2]]; !ok || at > cur {
			s.logouts[w[2]] = at
		}
	case len(w) == 3 && w[0] == "verify":
		now, err := number(w[1])
		if err != nil {
			fmt.Fprintln(out, "err "+err.Error())
			return
		}
		p, err := s.check(now, "access", w[2])
		if err != nil {
			fmt.Fprintln(out, "err "+err.Error())
			return
		}
		fmt.Fprintln(out, "ok "+p.sub)
	case len(w) == 3 && w[0] == "refresh":
		now, err := number(w[1])
		if err != nil {
			fmt.Fprintln(out, "err "+err.Error())
			return
		}
		fmt.Fprintln(out, s.refresh(now, w[2]))
	default:
		fmt.Fprintln(out, "err command")
	}
}

func run(input string) string {
	s := newState()
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		s.command(&out, line)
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
