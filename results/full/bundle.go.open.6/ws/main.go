// The document store's command loop: one command per stdin line, one reply per stdout line.
package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

func run(input string) string {
	s := &Store{root: "."}
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if line == "" {
			continue
		}
		cmd, args, spaced := strings.Cut(line, " ")
		var reply string
		switch {
		case cmd == "root" && spaced:
			s.root = args
			continue
		case cmd == "get" && spaced:
			reply = s.Get(args)
		case cmd == "put" && spaced:
			reply = "err command"
			if path, text, ok := strings.Cut(args, " "); ok {
				reply = s.Put(path, text)
			}
		case cmd == "link" && spaced:
			reply = "err command"
			if path, target, ok := strings.Cut(args, " "); ok {
				reply = s.Link(path, target)
			}
		case cmd == "move" && spaced:
			reply = "err command"
			if from, to, ok := strings.Cut(args, " "); ok {
				reply = s.Move(from, to)
			}
		default:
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
