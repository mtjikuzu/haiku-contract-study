// The document store's command loop: one command per stdin line, one reply per stdout line.
package main

import (
	"errors"
	"fmt"
	"io"
	"os"
	"strings"
)

const maxLinks = 8

// store is one command at work: the store folder and how many links it has followed.
type store struct {
	root  string
	links int
}

type step struct {
	dots string // "." or "..", or empty for a name
	name DocName
	raw  string
	own  bool // typed by the customer, not from a link
}

func steps(text string, own bool) ([]step, error) {
	var out []step
	for _, p := range strings.Split(text, "/") {
		if !own && (p == "." || p == "..") {
			out = append(out, step{dots: p})
			continue
		}
		n, err := NewDocName(p)
		if err != nil {
			return nil, err
		}
		out = append(out, step{name: n, raw: p, own: own})
	}
	if own && len(out) > 8 {
		return nil, ErrRefused
	}
	return out, nil
}

func (s *store) dir(at []string) string { return strings.Join(append([]string{s.root}, at...), "/") }

// walk goes to the last name of a path without looking at it. It returns the real folder, as names
// below the root, and that last name. With follow, a link at the end is followed too; if the walk
// then ends at a folder, the last step has no name.
func (s *store) walk(todo []step, create, follow bool) ([]string, step, error) {
	var at []string
	for {
		st := todo[0]
		todo = todo[1:]
		if st.dots != "" {
			if st.dots == ".." {
				if len(at) == 0 {
					return nil, step{}, ErrRefused
				}
				at = at[:len(at)-1]
			}
			if len(todo) == 0 {
				return at, step{}, nil
			}
			continue
		}
		if len(todo) == 0 && !follow {
			return at, st, nil
		}
		path := s.dir(at) + "/" + st.raw
		info, err := os.Lstat(path)
		switch {
		case err != nil && len(todo) > 0 && create && st.own && os.IsNotExist(err):
			if os.Mkdir(path, 0o777) != nil {
				return nil, step{}, ErrIO
			}
			at = append(at[:len(at):len(at)], st.raw)
		case err != nil:
			return nil, step{}, ErrMissing
		case info.Mode()&os.ModeSymlink != 0:
			if s.links++; s.links > maxLinks {
				return nil, step{}, ErrRefused
			}
			text, err := os.Readlink(path)
			if err != nil {
				return nil, step{}, ErrIO
			}
			more, err := steps(text, false)
			if err != nil {
				return nil, step{}, err
			}
			todo = append(more, todo...)
		case len(todo) == 0:
			return at, st, nil
		case !info.IsDir():
			return nil, step{}, ErrMissing
		default:
			at = append(at[:len(at):len(at)], st.raw)
		}
	}
}

func (s *store) typed(path string, create, follow bool) ([]string, step, error) {
	st, err := steps(path, true)
	if err != nil {
		return nil, step{}, err
	}
	return s.walk(st, create, follow)
}

func (s *store) get(path string) (string, error) {
	at, last, err := s.typed(path, false, true)
	if err != nil {
		return "", err
	}
	if last.raw == "" {
		return "", ErrMissing
	}
	text, err := ReadDoc(s.dir(at), last.name)
	return "ok " + strings.TrimSpace(text), err
}

func (s *store) put(path, text string) (string, error) {
	at, last, err := s.typed(path, true, false)
	if err != nil {
		return "", err
	}
	p := s.dir(at) + "/" + last.raw
	if info, err := os.Lstat(p); err == nil && !info.Mode().IsRegular() {
		return "", ErrRefused
	}
	if os.WriteFile(p, []byte(text+"\n"), 0o666) != nil {
		return "", ErrIO
	}
	return "ok saved", nil
}

func (s *store) link(path, target string) (string, error) {
	st, err := steps(path, true)
	if err != nil {
		return "", err
	}
	if target == "" || target[0] == '/' {
		return "", ErrRefused
	}
	at, last, err := s.walk(st, false, false)
	if err != nil {
		return "", err
	}
	p := s.dir(at) + "/" + last.raw
	if _, err := os.Lstat(p); err == nil {
		return "", ErrRefused
	}
	if os.Symlink(target, p) != nil {
		return "", ErrIO
	}
	return "ok linked", nil
}

func (s *store) move(from, to string) (string, error) {
	a, err := steps(from, true)
	if err != nil {
		return "", err
	}
	b, err := steps(to, true)
	if err != nil {
		return "", err
	}
	fa, fl, err := s.walk(a, false, false)
	if err != nil {
		return "", err
	}
	src := s.dir(fa) + "/" + fl.raw
	if _, err := os.Lstat(src); err != nil {
		return "", ErrMissing
	}
	ta, tl, err := s.walk(b, false, false)
	if err != nil {
		return "", err
	}
	folder := s.dir(ta)
	if _, err := os.Lstat(folder + "/" + tl.raw); err == nil || strings.HasPrefix(folder+"/", src+"/") {
		return "", ErrRefused
	}
	if os.Rename(src, folder+"/"+tl.raw) != nil {
		return "", ErrIO
	}
	return "ok moved", nil
}

func (s *store) command(line string) (string, error) {
	cmd, rest, _ := strings.Cut(line, " ")
	a, b, two := strings.Cut(rest, " ")
	switch {
	case cmd == "get":
		return s.get(rest)
	case cmd == "put" && two:
		return s.put(a, b)
	case cmd == "link" && two:
		return s.link(a, b)
	case cmd == "move" && two:
		return s.move(a, b)
	}
	return "", errors.New("command")
}

func run(input string) string {
	root := "."
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if r, ok := strings.CutPrefix(line, "root "); ok {
			root = r
		} else if line != "" {
			reply, err := (&store{root: root}).command(line)
			if err != nil {
				reply = "err " + err.Error()
			}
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
