// The document store's command loop: one command per stdin line, one reply per stdout line.
package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

// reply runs one command against the store at root and returns its reply line.
func reply(root, line string) string {
	s := &store{root: root}
	switch {
	case strings.HasPrefix(line, "get "):
		text, err := s.getDoc(line[len("get "):])
		if err != nil {
			return "err " + err.Error()
		}
		return "ok " + strings.TrimSpace(text)

	case strings.HasPrefix(line, "put "):
		args := strings.SplitN(line[len("put "):], " ", 2)
		if len(args) != 2 {
			return "err command"
		}
		if err := s.putDoc(args[0], args[1]); err != nil {
			return "err " + err.Error()
		}
		return "ok saved"

	case strings.HasPrefix(line, "link "):
		args := strings.SplitN(line[len("link "):], " ", 2)
		if len(args) != 2 {
			return "err command"
		}
		if err := s.linkPath(args[0], args[1]); err != nil {
			return "err " + err.Error()
		}
		return "ok linked"

	case strings.HasPrefix(line, "move "):
		args := strings.SplitN(line[len("move "):], " ", 2)
		if len(args) != 2 {
			return "err command"
		}
		if err := s.movePath(args[0], args[1]); err != nil {
			return "err " + err.Error()
		}
		return "ok moved"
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
			fmt.Fprintln(&out, reply(root, line))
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
