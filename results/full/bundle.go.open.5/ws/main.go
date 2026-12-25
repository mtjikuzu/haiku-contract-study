// The document store's command loop: one command per stdin line, one reply per stdout line.
package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

// reply formats the reply for an operation: ok text on success, or "err" and the error.
func reply(err error, ok string) string {
	if err != nil {
		return "err " + err.Error()
	}
	return ok
}

func run(input string) string {
	root := "."
	var out strings.Builder
	emit := func(s string) { fmt.Fprintln(&out, s) }

	for _, line := range strings.Split(input, "\n") {
		if line == "" {
			continue
		}
		cmd, arg, ok := strings.Cut(line, " ")
		if !ok {
			emit("err command")
			continue
		}
		switch cmd {
		case "root":
			root = arg
		case "get":
			names, err := ParsePath(arg)
			if err != nil {
				emit(reply(err, ""))
				continue
			}
			text, err := getDoc(root, names)
			if err != nil {
				emit(reply(err, ""))
				continue
			}
			emit("ok " + strings.TrimSpace(text))
		case "put":
			p, text, ok := strings.Cut(arg, " ")
			if !ok {
				emit("err command")
				continue
			}
			names, err := ParsePath(p)
			if err != nil {
				emit(reply(err, ""))
				continue
			}
			emit(reply(putDoc(root, names, text), "ok saved"))
		case "link":
			p, target, ok := strings.Cut(arg, " ")
			if !ok {
				emit("err command")
				continue
			}
			names, err := ParsePath(p)
			if err != nil {
				emit(reply(err, ""))
				continue
			}
			emit(reply(linkDoc(root, names, target), "ok linked"))
		case "move":
			f, t, ok := strings.Cut(arg, " ")
			if !ok {
				emit("err command")
				continue
			}
			from, err := ParsePath(f)
			if err != nil {
				emit(reply(err, ""))
				continue
			}
			to, err := ParsePath(t)
			if err != nil {
				emit(reply(err, ""))
				continue
			}
			emit(reply(moveDoc(root, from, to), "ok moved"))
		default:
			emit("err command")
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
