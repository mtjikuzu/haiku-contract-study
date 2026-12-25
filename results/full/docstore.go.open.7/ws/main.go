// The document store's command loop: one command per stdin line, one reply per stdout line.
package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

func get(root, raw string) string {
	p, err := NewDocPath(raw)
	if err != nil {
		return "err " + err.Error()
	}
	text, err := ReadDoc(root, p)
	if err != nil {
		return "err " + err.Error()
	}
	return "ok " + strings.TrimSpace(text)
}

// put handles "PATH TEXT": the path has no spaces, and TEXT is everything after the first space.
func put(root, args string) string {
	raw, text, ok := strings.Cut(args, " ")
	if !ok {
		return "err command"
	}
	p, err := NewDocPath(raw)
	if err != nil {
		return "err " + err.Error()
	}
	if err := WriteDoc(root, p, text); err != nil {
		return "err " + err.Error()
	}
	return "ok saved"
}

func run(input string) string {
	root := "."
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if r, ok := strings.CutPrefix(line, "root "); ok {
			root = r
		} else if raw, ok := strings.CutPrefix(line, "get "); ok {
			fmt.Fprintln(&out, get(root, raw))
		} else if args, ok := strings.CutPrefix(line, "put "); ok {
			fmt.Fprintln(&out, put(root, args))
		} else if line != "" {
			fmt.Fprintln(&out, "err command")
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
