// The document store's command loop: one command per stdin line, one reply per stdout line.
package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

// locate splits a customer path, refuses anything that is not plain names, and walks the folders
// without following symlinks. With create set it makes missing folders.
func locate(root, raw string, create bool) (string, DocName, error) {
	parts := strings.Split(strings.TrimPrefix(strings.ReplaceAll(raw, "\\", "/"), "./"), "/")
	if len(parts) > 5 {
		return "", DocName{}, ErrRefused
	}
	var name DocName
	for _, p := range parts {
		n, err := NewDocName(p)
		if err != nil {
			return "", DocName{}, err
		}
		name = n
	}
	folder := root
	for _, p := range parts[:len(parts)-1] {
		folder += "/" + p
		st, err := os.Lstat(folder)
		switch {
		case err != nil && !create:
			return "", name, ErrMissing
		case err != nil:
			if os.Mkdir(folder, 0o755) != nil {
				return "", name, ErrIO
			}
		case st.Mode()&os.ModeSymlink != 0:
			return "", name, ErrRefused
		case !st.IsDir():
			return "", name, ErrMissing
		}
	}
	return folder, name, nil
}

func put(root, raw, text string) string {
	folder, name, err := locate(root, raw, true)
	if err != nil {
		return "err " + err.Error()
	}
	path := folder + "/" + name.s
	if st, err := os.Lstat(path); err == nil && !st.Mode().IsRegular() {
		return "err refused"
	}
	if os.WriteFile(path, []byte(text+"\n"), 0o644) != nil {
		return "err io"
	}
	return "ok saved"
}

func get(root, raw string) string {
	folder, name, err := locate(root, raw, false)
	if err != nil {
		return "err " + err.Error()
	}
	text, err := ReadDoc(folder, name)
	if err != nil {
		return "err " + err.Error()
	}
	return "ok " + strings.TrimSpace(text)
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
			path, text, _ := strings.Cut(rest, " ")
			fmt.Fprintln(&out, put(root, path, text))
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
