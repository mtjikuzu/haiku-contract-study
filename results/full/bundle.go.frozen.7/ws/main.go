// The document store's command loop: one command per stdin line, one reply per stdout line.
package main

import (
	"errors"
	"fmt"
	"io"
	"io/fs"
	"os"
	"strings"
)

func reply(err error) string {
	return "err " + err.Error()
}

// lstatExists reports whether something is at full, without following a link.
func lstatExists(full string) (bool, error) {
	_, err := os.Lstat(full)
	if errors.Is(err, fs.ErrNotExist) {
		return false, nil
	}
	if err != nil {
		return false, ErrIO
	}
	return true, nil
}

func get(root, raw string) string {
	names, err := parsePath(raw)
	if err != nil {
		return reply(err)
	}
	w := &walker{root: root}
	n, err := w.walk(nil, names)
	if err != nil {
		return reply(err)
	}
	switch n.kind {
	case kMissing, kDir:
		return "err missing"
	case kFile:
	default:
		return "err refused"
	}
	// The place is a real file reached without any symlink, so ReadDoc reads exactly it.
	doc, err := NewDocName(n.stack[len(n.stack)-1])
	if err != nil {
		return reply(err)
	}
	text, err := ReadDoc(w.full(n.stack[:len(n.stack)-1]), doc)
	if err != nil {
		return reply(err)
	}
	return "ok " + strings.TrimSpace(text)
}

func put(root, raw, text string) string {
	names, err := parsePath(raw)
	if err != nil {
		return reply(err)
	}
	w := &walker{root: root}
	folder, made, err := w.makeFolders(names)
	if err != nil {
		return reply(err)
	}
	last := names[len(names)-1]
	planned := folder
	for _, name := range made {
		planned = child(planned, name)
	}
	target := child(planned, last)
	// The document's own name must be free or a plain file. Nothing can be in a folder not yet made.
	if len(made) == 0 {
		st, err := os.Lstat(w.full(target))
		if err == nil && !st.Mode().IsRegular() {
			return "err refused"
		}
		if err != nil && !errors.Is(err, fs.ErrNotExist) {
			return reply(ErrIO)
		}
	}
	p := folder
	for _, name := range made {
		p = child(p, name)
		if err := os.Mkdir(w.full(p), 0o755); err != nil {
			return reply(ErrIO)
		}
	}
	if err := os.WriteFile(w.full(child(p, last)), []byte(text+"\n"), 0o644); err != nil {
		return reply(ErrIO)
	}
	return "ok saved"
}

func link(root, raw, target string) string {
	names, err := parsePath(raw)
	if err != nil {
		return reply(err)
	}
	if strings.HasPrefix(target, "/") {
		return "err refused"
	}
	w := &walker{root: root}
	folder, made, err := w.makeFolders(names)
	if err != nil {
		return reply(err)
	}
	if len(made) > 0 {
		return "err missing"
	}
	here := child(folder, names[len(names)-1])
	taken, err := lstatExists(w.full(here))
	if err != nil {
		return reply(err)
	}
	if taken {
		return "err refused"
	}
	if err := os.Symlink(target, w.full(here)); err != nil {
		return reply(ErrIO)
	}
	return "ok linked"
}

func move(root, rawFrom, rawTo string) string {
	from, err := parsePath(rawFrom)
	if err != nil {
		return reply(err)
	}
	to, err := parsePath(rawTo)
	if err != nil {
		return reply(err)
	}
	w := &walker{root: root}
	fromFolder, err := w.folderOf(from)
	if err != nil {
		return reply(err)
	}
	fromHere := child(fromFolder, from[len(from)-1])
	st, err := os.Lstat(w.full(fromHere))
	if errors.Is(err, fs.ErrNotExist) {
		return "err missing"
	}
	if err != nil {
		return reply(ErrIO)
	}
	toFolder, err := w.folderOf(to)
	if err != nil {
		return reply(err)
	}
	toHere := child(toFolder, to[len(to)-1])
	taken, err := lstatExists(w.full(toHere))
	if err != nil {
		return reply(err)
	}
	if taken {
		return "err refused"
	}
	if st.IsDir() && within(toFolder, fromHere) {
		return "err refused" // a folder moved into itself
	}
	if err := os.Rename(w.full(fromHere), w.full(toHere)); err != nil {
		return reply(ErrIO)
	}
	return "ok moved"
}

func do(root, line string) string {
	cmd, rest, found := strings.Cut(line, " ")
	if !found {
		return "err command"
	}
	switch cmd {
	case "get":
		return get(root, rest)
	case "put":
		if path, text, ok := strings.Cut(rest, " "); ok {
			return put(root, path, text)
		}
	case "link":
		if path, target, ok := strings.Cut(rest, " "); ok {
			return link(root, path, target)
		}
	case "move":
		if from, to, ok := strings.Cut(rest, " "); ok {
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
		} else if line != "" {
			fmt.Fprintln(&out, do(root, line))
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
