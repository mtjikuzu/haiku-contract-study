// The document store's command loop: one command per stdin line, one reply per stdout line.
package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

// dispatch returns the reply to one command line, which is not empty and not a root line.
func dispatch(root, line string) string {
	verb, args, found := strings.Cut(line, " ")
	if !found {
		return "err command" // a verb with no arguments, such as "get" or "root"
	}
	switch verb {
	case "get":
		return get(root, args)
	case "put":
		if path, text, ok := strings.Cut(args, " "); ok {
			return put(root, path, text)
		}
	case "link":
		if path, target, ok := strings.Cut(args, " "); ok {
			return link(root, path, target)
		}
	case "move":
		if from, to, ok := strings.Cut(args, " "); ok {
			return move(root, from, to)
		}
	}
	return "err command"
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
		fmt.Fprintln(&out, dispatch(root, line))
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
