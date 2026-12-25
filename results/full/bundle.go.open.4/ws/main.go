// The document store's command loop: one command per stdin line, one reply per stdout line.
package main

import (
	"errors"
	"fmt"
	"io"
	"os"
	"strings"
)

// withStore runs fn on a walker over the store at root.
func withStore(root string, fn func(w *walker) error) error {
	r, err := os.OpenRoot(root)
	if err != nil {
		return ErrIO
	}
	defer r.Close()
	return fn(&walker{root: r})
}

func doGet(root, raw string) (string, error) {
	p, err := ParsePath(raw)
	if err != nil {
		return "", err
	}
	var text string
	err = withStore(root, func(w *walker) error {
		var e error
		text, e = w.get(p)
		return e
	})
	if err != nil {
		return "", err
	}
	return text, nil
}

func doPut(root, raw, text string) error {
	p, err := ParsePath(raw)
	if err != nil {
		return err
	}
	return withStore(root, func(w *walker) error { return w.put(p, text) })
}

func doLink(root, raw, target string) error {
	p, err := ParsePath(raw)
	if err != nil {
		return err
	}
	if strings.HasPrefix(target, "/") || strings.ContainsRune(target, 0) {
		return ErrRefused
	}
	return withStore(root, func(w *walker) error { return w.link(p, target) })
}

func doMove(root, rawFrom, rawTo string) error {
	from, err := ParsePath(rawFrom)
	if err != nil {
		return err
	}
	to, err := ParsePath(rawTo)
	if err != nil {
		return err
	}
	return withStore(root, func(w *walker) error { return w.move(from, to) })
}

// command runs one command line (already split into its word and the rest) and returns its reply.
func command(root, cmd, args string, found bool) string {
	malformed := "err " + ErrCommand.Error()
	switch cmd {
	case "get":
		if !found {
			return malformed
		}
		text, err := doGet(root, args)
		if err != nil {
			return "err " + errText(err)
		}
		return "ok " + strings.TrimSpace(text)
	case "put", "link", "move":
		// Two arguments: the first is a path, and the second is the rest of the line.
		first, second, ok := strings.Cut(args, " ")
		if !found || !ok || (cmd != "put" && second == "") {
			return malformed
		}
		var err error
		reply := ""
		switch cmd {
		case "put":
			err, reply = doPut(root, first, second), "ok saved"
		case "link":
			err, reply = doLink(root, first, second), "ok linked"
		case "move":
			err, reply = doMove(root, first, second), "ok moved"
		}
		if err != nil {
			return "err " + errText(err)
		}
		return reply
	default:
		return malformed
	}
}

// errText is the word after "err" for a failed command.
func errText(err error) string {
	for _, e := range []error{ErrMissing, ErrRefused, ErrCommand} {
		if errors.Is(err, e) {
			return e.Error()
		}
	}
	return ErrIO.Error()
}

func run(input string) string {
	root := "."
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if line == "" {
			continue
		}
		cmd, args, found := strings.Cut(line, " ")
		if cmd == "root" && found {
			root = args
			continue
		}
		fmt.Fprintln(&out, command(root, cmd, args, found))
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
