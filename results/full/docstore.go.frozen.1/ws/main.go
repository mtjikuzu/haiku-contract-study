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
	p, err := parsePath(raw)
	if err != nil {
		return "err " + err.Error()
	}
	dir, err := folderFor(root, p.folders, false)
	if err != nil {
		return "err " + err.Error()
	}
	text, err := ReadDoc(dir, p.name)
	if err != nil {
		return "err " + err.Error()
	}
	return "ok " + strings.TrimSpace(text)
}

// put saves text and a newline as the document at raw, making missing folders.
// An existing document is replaced; a symlink or folder in its place is refused.
func put(root, raw, text string) string {
	p, err := parsePath(raw)
	if err != nil {
		return "err " + err.Error()
	}
	dir, err := folderFor(root, p.folders, true)
	if err != nil {
		return "err " + err.Error()
	}
	target := dir + "/" + p.name.s
	if st, err := os.Lstat(target); err == nil {
		if st.Mode()&os.ModeSymlink != 0 || st.IsDir() {
			return "err " + ErrRefused.Error()
		}
	} else if !errors.Is(err, fs.ErrNotExist) {
		return "err " + ErrIO.Error()
	}
	// Write a temporary file in the same folder, then rename it over the target.
	// Its name starts with a dot, so get never returns it.
	tmp, err := os.CreateTemp(dir, ".put-*")
	if err != nil {
		return "err " + ErrIO.Error()
	}
	defer os.Remove(tmp.Name()) // does nothing once the rename has moved it
	_, err = tmp.WriteString(text + "\n")
	if err == nil {
		err = tmp.Chmod(0o644)
	}
	if cerr := tmp.Close(); err == nil {
		err = cerr
	}
	if err != nil {
		return "err " + ErrIO.Error()
	}
	if err := os.Rename(tmp.Name(), target); err != nil {
		return "err " + ErrIO.Error()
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
		} else if rest, ok := strings.CutPrefix(line, "put "); ok && strings.Contains(rest, " ") {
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
