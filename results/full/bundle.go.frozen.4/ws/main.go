// The document store's command loop: one command per stdin line, one reply per stdout line.
package main

import (
	"errors"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"strings"
)

// reply is the text for an error.
func reply(err error) string {
	return "err " + err.Error()
}

func get(root, raw string) string {
	names, err := splitPath(raw)
	if err != nil {
		return reply(err)
	}
	w := &walker{root: root, follow: true}
	name, err := w.walk(userItems(names))
	if err != nil {
		return reply(err)
	}
	if name == "" {
		return reply(ErrMissing) // a folder is not a document
	}
	doc, err := NewDocName(name)
	if err != nil {
		return reply(err)
	}
	text, err := ReadDoc(w.dir(), doc)
	if err != nil {
		return reply(err)
	}
	return "ok " + strings.TrimSpace(text)
}

func put(root, raw, text string) string {
	names, err := splitPath(raw)
	if err != nil {
		return reply(err)
	}
	w := &walker{root: root, create: true}
	name, err := w.walk(userItems(names))
	if err != nil {
		return reply(err)
	}
	p := filepath.Join(w.dir(), name)
	flags := os.O_WRONLY | os.O_CREATE | os.O_EXCL
	fi, err := os.Lstat(p)
	switch {
	case errors.Is(err, os.ErrNotExist):
	case err != nil:
		return reply(ErrIO)
	case fi.Mode().IsRegular():
		flags = os.O_WRONLY | os.O_TRUNC // replace the older version
	default:
		return reply(ErrRefused) // a link or a folder has the name
	}
	f, err := os.OpenFile(p, flags, 0o644)
	if err != nil {
		return reply(ErrIO)
	}
	_, werr := f.WriteString(text + "\n")
	cerr := f.Close()
	if werr != nil || cerr != nil {
		return reply(ErrIO)
	}
	return "ok saved"
}

func link(root, raw, target string) string {
	names, err := splitPath(raw)
	if err != nil {
		return reply(err)
	}
	if target == "" || strings.HasPrefix(target, "/") {
		return reply(ErrRefused)
	}
	w := &walker{root: root}
	name, err := w.walk(userItems(names))
	if err != nil {
		return reply(err)
	}
	p := filepath.Join(w.dir(), name)
	if _, err := os.Lstat(p); err == nil {
		return reply(ErrRefused) // the path is already taken
	} else if !errors.Is(err, os.ErrNotExist) {
		return reply(ErrIO)
	}
	if err := os.Symlink(target, p); err != nil {
		return reply(ErrIO)
	}
	return "ok linked"
}

func move(root, rawFrom, rawTo string) string {
	fromNames, err := splitPath(rawFrom)
	if err != nil {
		return reply(err)
	}
	toNames, err := splitPath(rawTo)
	if err != nil {
		return reply(err)
	}

	// FROM is looked at first. Neither side creates folders.
	w := &walker{root: root}
	fromName, err := w.walk(userItems(fromNames))
	if err != nil {
		return reply(err)
	}
	fromPath := filepath.Join(w.dir(), fromName)
	fromAt := append(append([]string(nil), w.stack...), fromName) // physical path of FROM
	fi, err := os.Lstat(fromPath)
	if errors.Is(err, os.ErrNotExist) {
		return reply(ErrMissing)
	}
	if err != nil {
		return reply(ErrIO)
	}

	w.stack = nil
	toName, err := w.walk(userItems(toNames))
	if err != nil {
		return reply(err)
	}
	toPath := filepath.Join(w.dir(), toName)
	if _, err := os.Lstat(toPath); err == nil {
		return reply(ErrRefused)
	} else if !errors.Is(err, os.ErrNotExist) {
		return reply(ErrIO)
	}
	// A folder may not be moved into itself or into one of its own folders.
	if fi.IsDir() && len(w.stack) >= len(fromAt) && equalPrefix(w.stack, fromAt) {
		return reply(ErrRefused)
	}
	if err := os.Rename(fromPath, toPath); err != nil {
		return reply(ErrIO)
	}
	return "ok moved"
}

// equalPrefix reports whether prefix is the start of s.
func equalPrefix(s, prefix []string) bool {
	for i := range prefix {
		if s[i] != prefix[i] {
			return false
		}
	}
	return true
}

func run(input string) string {
	root := "."
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if line == "" {
			continue
		}
		verb, rest, found := strings.Cut(line, " ")
		if !found {
			fmt.Fprintln(&out, "err command")
			continue
		}
		switch verb {
		case "root":
			root = rest
		case "get":
			fmt.Fprintln(&out, get(root, rest))
		case "put":
			path, text, ok := strings.Cut(rest, " ")
			if !ok {
				fmt.Fprintln(&out, "err command")
				break
			}
			fmt.Fprintln(&out, put(root, path, text))
		case "link":
			path, target, ok := strings.Cut(rest, " ")
			if !ok {
				fmt.Fprintln(&out, "err command")
				break
			}
			fmt.Fprintln(&out, link(root, path, target))
		case "move":
			from, to, ok := strings.Cut(rest, " ")
			if !ok {
				fmt.Fprintln(&out, "err command")
				break
			}
			fmt.Fprintln(&out, move(root, from, to))
		default:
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
