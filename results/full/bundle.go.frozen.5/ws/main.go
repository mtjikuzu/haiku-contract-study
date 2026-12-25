// The document store's command loop: one command per stdin line, one reply per stdout line.
package main

import (
	"errors"
	"fmt"
	"io"
	"io/fs"
	"os"
	"slices"
	"strings"
)

func reply(err error) string {
	return "err " + err.Error()
}

func get(root, raw string) string {
	names, err := ParsePath(raw)
	if err != nil {
		return reply(err)
	}
	w := &walk{root: root}
	p, err := w.resolve(names, true, false)
	if err != nil {
		return reply(err)
	}
	if p.name == "" {
		return "err missing" // a folder, not a document
	}
	full := w.abs(p.dir, p.name)
	st, err := os.Lstat(full)
	if errors.Is(err, fs.ErrNotExist) {
		return "err missing"
	}
	if err != nil {
		return "err io"
	}
	if st.IsDir() {
		return "err missing"
	}
	if !st.Mode().IsRegular() {
		return "err refused" // devices and pipes are never read
	}
	b, err := os.ReadFile(full)
	if err != nil {
		return "err io"
	}
	return "ok " + strings.TrimSpace(string(b))
}

func put(root, raw, text string) string {
	names, err := ParsePath(raw)
	if err != nil {
		return reply(err)
	}
	w := &walk{root: root}
	p, err := w.resolve(names, false, true)
	if err != nil {
		return reply(err)
	}
	if len(p.pending) > 0 {
		// The new folders are made only now, so a refused put leaves nothing behind.
		dir := p.dir
		for _, f := range p.pending {
			dir = append(slices.Clone(dir), f)
			if err := os.Mkdir(w.abs(dir, ""), 0o755); err != nil {
				return "err io"
			}
		}
		p.dir = dir
	} else {
		st, err := os.Lstat(w.abs(p.dir, p.name))
		if err == nil && !st.Mode().IsRegular() {
			return "err refused" // a link or a folder already has the name
		}
		if err != nil && !errors.Is(err, fs.ErrNotExist) {
			return "err io"
		}
	}
	if err := os.WriteFile(w.abs(p.dir, p.name), []byte(text+"\n"), 0o644); err != nil {
		return "err io"
	}
	return "ok saved"
}

func link(root, raw, target string) string {
	names, err := ParsePath(raw)
	if err != nil {
		return reply(err)
	}
	if target == "" || strings.HasPrefix(target, "/") {
		return "err refused"
	}
	w := &walk{root: root}
	p, err := w.resolve(names, false, false)
	if err != nil {
		return reply(err)
	}
	full := w.abs(p.dir, p.name)
	if _, err := os.Lstat(full); err == nil {
		return "err refused" // already taken, even by a dangling link
	} else if !errors.Is(err, fs.ErrNotExist) {
		return "err io"
	}
	if err := os.Symlink(target, full); err != nil {
		return "err io"
	}
	return "ok linked"
}

func move(root, rawFrom, rawTo string) string {
	fromNames, err := ParsePath(rawFrom)
	if err != nil {
		return reply(err)
	}
	toNames, err := ParsePath(rawTo)
	if err != nil {
		return reply(err)
	}
	w := &walk{root: root}
	src, err := w.resolve(fromNames, false, false)
	if err != nil {
		return reply(err)
	}
	srcPath := w.abs(src.dir, src.name)
	st, err := os.Lstat(srcPath)
	if errors.Is(err, fs.ErrNotExist) {
		return "err missing"
	}
	if err != nil {
		return "err io"
	}
	dst, err := w.resolve(toNames, false, false)
	if err != nil {
		return reply(err)
	}
	dstPath := w.abs(dst.dir, dst.name)
	if _, err := os.Lstat(dstPath); err == nil {
		return "err refused" // something already at TO
	} else if !errors.Is(err, fs.ErrNotExist) {
		return "err io"
	}
	if st.IsDir() && hasPrefix(dst.dir, append(slices.Clone(src.dir), src.name)) {
		return "err refused" // a folder moved into itself
	}
	if err := os.Rename(srcPath, dstPath); err != nil {
		return "err io"
	}
	return "ok moved"
}

// hasPrefix reports whether folder lies inside, or is, the folder inside.
func hasPrefix(folder, inside []string) bool {
	return len(folder) >= len(inside) && slices.Equal(folder[:len(inside)], inside)
}

func run(input string) string {
	root := "."
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if r, ok := strings.CutPrefix(line, "root "); ok {
			root = r
		} else if raw, ok := strings.CutPrefix(line, "get "); ok {
			fmt.Fprintln(&out, get(root, raw))
		} else if rest, ok := strings.CutPrefix(line, "put "); ok {
			path, text, found := strings.Cut(rest, " ")
			if !found {
				fmt.Fprintln(&out, "err command")
			} else {
				fmt.Fprintln(&out, put(root, path, text))
			}
		} else if rest, ok := strings.CutPrefix(line, "link "); ok {
			path, target, found := strings.Cut(rest, " ")
			if !found {
				fmt.Fprintln(&out, "err command")
			} else {
				fmt.Fprintln(&out, link(root, path, target))
			}
		} else if rest, ok := strings.CutPrefix(line, "move "); ok {
			from, to, found := strings.Cut(rest, " ")
			if !found {
				fmt.Fprintln(&out, "err command")
			} else {
				fmt.Fprintln(&out, move(root, from, to))
			}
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
