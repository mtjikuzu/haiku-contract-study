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

func get(root, raw string) string {
	folders, name, err := ParsePath(raw)
	if err != nil {
		return "err " + err.Error()
	}
	dir, err := folderDir(root, folders, false)
	if err != nil {
		return "err " + err.Error()
	}
	text, err := ReadDoc(dir, name)
	if err != nil {
		return "err " + err.Error()
	}
	return "ok " + strings.TrimSpace(text)
}

func put(root, raw, text string) string {
	folders, name, err := ParsePath(raw)
	if err != nil {
		return "err " + err.Error()
	}
	dir, err := folderDir(root, folders, true)
	if err != nil {
		return "err " + err.Error()
	}
	final := dir + "/" + name.s
	st, err := os.Lstat(final)
	if err == nil && (st.IsDir() || st.Mode()&os.ModeSymlink != 0) {
		return "err refused"
	}
	if err != nil && !errors.Is(err, fs.ErrNotExist) {
		return "err io"
	}
	if err := writeDoc(dir, final, text+"\n"); err != nil {
		return "err io"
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
		} else if rest, ok := strings.CutPrefix(line, "put "); ok {
			path, text, found := strings.Cut(rest, " ")
			if !found {
				fmt.Fprintln(&out, "err command")
			} else {
				fmt.Fprintln(&out, put(root, path, text))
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
