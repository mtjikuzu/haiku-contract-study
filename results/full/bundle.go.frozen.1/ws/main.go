// The document store's command loop: one command per stdin line, one reply per stdout line.
package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

func run(input string) string {
	root := "."
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if line == "" {
			continue
		}
		if r, ok := strings.CutPrefix(line, "root "); ok {
			root = r
			continue
		}
		// A fresh walker per command, so the links one command follows are counted on their own.
		w := &walker{root: root}
		cmd, rest, found := strings.Cut(line, " ")
		var reply string
		switch {
		case cmd == "get" && found:
			reply = w.get(rest)
		case cmd == "put" && found:
			path, text, ok := strings.Cut(rest, " ")
			if !ok {
				reply = "err command"
			} else {
				reply = w.put(path, text)
			}
		case cmd == "link" && found:
			path, target, ok := strings.Cut(rest, " ")
			if !ok {
				reply = "err command"
			} else {
				reply = w.link(path, target)
			}
		case cmd == "move" && found:
			from, to, ok := strings.Cut(rest, " ")
			if !ok {
				reply = "err command"
			} else {
				reply = w.move(from, to)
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
