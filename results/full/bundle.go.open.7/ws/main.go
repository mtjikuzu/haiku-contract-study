// The document store's command loop: one command per stdin line, one reply per stdout line.
package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

// withStore runs f on the store at root, and turns its result into a reply line.
func withStore(root string, f func(*store) (string, error)) string {
	r, err := os.OpenRoot(root)
	if err != nil {
		return "err io"
	}
	defer r.Close()
	reply, err := f(&store{root: r})
	if err != nil {
		return "err " + err.Error()
	}
	return reply
}

func get(root, raw string) string {
	names, err := NewDocPath(raw)
	if err != nil {
		return "err " + err.Error()
	}
	return withStore(root, func(s *store) (string, error) {
		text, err := s.get(names)
		if err != nil {
			return "", err
		}
		return "ok " + strings.TrimSpace(text), nil
	})
}

func put(root, raw, text string) string {
	names, err := NewDocPath(raw)
	if err != nil {
		return "err " + err.Error()
	}
	return withStore(root, func(s *store) (string, error) {
		if err := s.put(names, text); err != nil {
			return "", err
		}
		return "ok saved", nil
	})
}

func link(root, raw, target string) string {
	names, err := NewDocPath(raw)
	if err != nil {
		return "err " + err.Error()
	}
	// An absolute target is refused; it is not looked at against the store.
	if target == "" || strings.HasPrefix(target, "/") || strings.ContainsRune(target, 0) {
		return "err refused"
	}
	return withStore(root, func(s *store) (string, error) {
		if err := s.link(names, target); err != nil {
			return "", err
		}
		return "ok linked", nil
	})
}

func move(root, rawFrom, rawTo string) string {
	from, err := NewDocPath(rawFrom)
	if err != nil {
		return "err " + err.Error()
	}
	to, err := NewDocPath(rawTo)
	if err != nil {
		return "err " + err.Error()
	}
	return withStore(root, func(s *store) (string, error) {
		if err := s.move(from, to); err != nil {
			return "", err
		}
		return "ok moved", nil
	})
}

func run(input string) string {
	root := "."
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if r, ok := strings.CutPrefix(line, "root "); ok {
			root = r
			continue
		}
		if line == "" {
			continue
		}
		var reply string
		if raw, ok := strings.CutPrefix(line, "get "); ok {
			reply = get(root, raw)
		} else if args, ok := strings.CutPrefix(line, "put "); ok {
			// put PATH TEXT: TEXT is the rest of the line, spaces and all.
			if path, text, ok := strings.Cut(args, " "); ok {
				reply = put(root, path, text)
			}
		} else if args, ok := strings.CutPrefix(line, "link "); ok {
			// link PATH TARGET: TARGET is the rest of the line.
			if path, target, ok := strings.Cut(args, " "); ok {
				reply = link(root, path, target)
			}
		} else if args, ok := strings.CutPrefix(line, "move "); ok {
			// move FROM TO: the names are checked by the naming rules, so a space is refused there.
			if from, to, ok := strings.Cut(args, " "); ok {
				reply = move(root, from, to)
			}
		}
		if reply == "" {
			reply = "err command"
		}
		fmt.Fprintln(&out, reply)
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
