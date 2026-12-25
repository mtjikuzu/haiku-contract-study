// The document store's command loop: one command per stdin line, one reply per stdout line.
package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

// reply is the reply line for a command: ok, or "err" and the reason.
func reply(err error, ok string) string {
	if err != nil {
		return "err " + err.Error()
	}
	return ok
}

// inStore opens the store at root afresh and runs f on it.
func inStore(root string, f func(s *store) string) string {
	s, err := openStore(root)
	if err != nil {
		return reply(err, "")
	}
	return f(s)
}

func command(root, line string) string {
	verb, rest, found := strings.Cut(line, " ")
	if !found {
		return "err command"
	}
	switch verb {
	case "get":
		names, err := NewPath(rest)
		if err != nil {
			return reply(err, "")
		}
		return inStore(root, func(s *store) string {
			text, err := s.get(names)
			if err != nil {
				return reply(err, "")
			}
			return "ok " + strings.TrimSpace(text)
		})

	case "put":
		pathText, text, ok := strings.Cut(rest, " ")
		if !ok {
			return "err command"
		}
		names, err := NewPath(pathText)
		if err != nil {
			return reply(err, "")
		}
		return inStore(root, func(s *store) string {
			return reply(s.put(names, text), "ok saved")
		})

	case "link":
		pathText, targetText, ok := strings.Cut(rest, " ")
		if !ok {
			return "err command"
		}
		names, err := NewPath(pathText)
		if err != nil {
			return reply(err, "")
		}
		target, err := NewLinkTarget(targetText)
		if err != nil {
			return reply(err, "")
		}
		return inStore(root, func(s *store) string {
			return reply(s.link(names, target), "ok linked")
		})

	case "move":
		fromText, toText, ok := strings.Cut(rest, " ")
		if !ok {
			return "err command"
		}
		from, err := NewPath(fromText)
		if err != nil {
			return reply(err, "")
		}
		to, err := NewPath(toText)
		if err != nil {
			return reply(err, "")
		}
		return inStore(root, func(s *store) string {
			return reply(s.move(from, to), "ok moved")
		})
	}
	return "err command"
}

func run(input string) string {
	root := "."
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if r, ok := strings.CutPrefix(line, "root "); ok {
			root = r
		} else if line != "" {
			fmt.Fprintln(&out, command(root, line))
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
