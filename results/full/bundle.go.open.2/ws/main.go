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
		cmd, args, found := strings.Cut(line, " ")
		var reply string
		switch {
		case cmd == "root" && found:
			root = args
			continue
		case cmd == "get" && found:
			reply = get(root, args)
		case cmd == "link" && found:
			reply = link(root, args)
		case cmd == "move" && found:
			reply = move(root, args)
		case cmd == "put" && found:
			rawPath, text, ok := strings.Cut(args, " ")
			if !ok {
				reply = "err command"
			} else {
				reply = put(root, rawPath, text)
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
