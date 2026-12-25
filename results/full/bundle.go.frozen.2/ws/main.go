// The document store's command loop: one command per stdin line, one reply per stdout line.
package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

func reply(err error) string {
	return "err " + err.Error()
}

func get(root, raw string) string {
	parts, err := userPath(raw)
	if err != nil {
		return reply(err)
	}
	w := &walker{root: root}
	p, err := w.walk(parts, false, true)
	if err != nil {
		return reply(err)
	}
	switch p.kind {
	case kFile:
	case kOther:
		return "err refused"
	default: // missing, or a folder
		return "err missing"
	}
	name, err := NewDocName(p.name)
	if err != nil {
		return reply(err)
	}
	text, err := ReadDoc(w.abs(p.dir, ""), name)
	if err != nil {
		return reply(err)
	}
	return "ok " + strings.TrimSpace(text)
}

func put(root, raw, text string) string {
	parts, err := userPath(raw)
	if err != nil {
		return reply(err)
	}
	w := &walker{root: root}
	p, err := w.walk(parts, true, false)
	if err != nil {
		return reply(err)
	}
	if p.kind != kMissing && p.kind != kFile {
		return "err refused" // a folder or a link already has the name
	}
	if err := os.WriteFile(w.abs(p.dir, p.name), []byte(text+"\n"), 0o644); err != nil {
		return reply(ErrIO)
	}
	return "ok saved"
}

func link(root, raw, target string) string {
	parts, err := userPath(raw)
	if err != nil {
		return reply(err)
	}
	if target == "" || strings.HasPrefix(target, "/") {
		return "err refused"
	}
	w := &walker{root: root}
	p, err := w.walk(parts, false, false)
	if err != nil {
		return reply(err)
	}
	if p.kind != kMissing {
		return "err refused"
	}
	if err := os.Symlink(target, w.abs(p.dir, p.name)); err != nil {
		return reply(ErrIO)
	}
	return "ok linked"
}

func move(root, rawFrom, rawTo string) string {
	from, err := userPath(rawFrom)
	if err != nil {
		return reply(err)
	}
	to, err := userPath(rawTo)
	if err != nil {
		return reply(err)
	}
	w := &walker{root: root}
	f, err := w.walk(from, false, false)
	if err != nil {
		return reply(err)
	}
	if f.kind == kMissing {
		return "err missing"
	}
	t, err := w.walk(to, false, false)
	if err != nil {
		return reply(err)
	}
	if t.kind != kMissing {
		return "err refused"
	}
	if f.kind == kDir && within(t.dir, push(f.dir, f.name)) {
		return "err refused" // a folder moved into itself
	}
	if err := os.Rename(w.abs(f.dir, f.name), w.abs(t.dir, t.name)); err != nil {
		return reply(ErrIO)
	}
	return "ok moved"
}

func run(input string) string {
	root := "."
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		op, rest, ok := strings.Cut(line, " ")
		switch {
		case op == "root" && ok:
			root = rest
			if root == "" {
				root = "." // an empty root would make paths absolute
			}
		case op == "get" && ok:
			fmt.Fprintln(&out, get(root, rest))
		case op == "put" && ok:
			raw, text, both := strings.Cut(rest, " ")
			if !both {
				fmt.Fprintln(&out, "err command")
				break
			}
			fmt.Fprintln(&out, put(root, raw, text))
		case op == "link" && ok:
			raw, target, both := strings.Cut(rest, " ")
			if !both {
				fmt.Fprintln(&out, "err command")
				break
			}
			fmt.Fprintln(&out, link(root, raw, target))
		case op == "move" && ok:
			from, to, both := strings.Cut(rest, " ")
			if !both {
				fmt.Fprintln(&out, "err command")
				break
			}
			fmt.Fprintln(&out, move(root, from, to))
		case line != "":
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
