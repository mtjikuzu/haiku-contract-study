// The document store's command loop: one command per stdin line, one reply per stdout line.
package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

func get(root, raw string) string {
	folders, name, err := SplitPath(raw)
	if err != nil {
		return "err " + err.Error()
	}
	dir, err := FolderPath(root, folders)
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
	folders, name, err := SplitPath(raw)
	if err != nil {
		return "err " + err.Error()
	}
	dir, err := MakeFolders(root, folders)
	if err != nil {
		return "err " + err.Error()
	}
	if err := SaveDoc(dir, name, text); err != nil {
		return "err " + err.Error()
	}
	return "ok saved"
}

func run(input string) string {
	root := "."
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if r, ok := strings.CutPrefix(line, "root "); ok {
			// An empty root would make paths absolute ("/name"), so it is ignored.
			if r != "" {
				root = r
			}
		} else if raw, ok := strings.CutPrefix(line, "get "); ok {
			fmt.Fprintln(&out, get(root, raw))
		} else if raw, ok := strings.CutPrefix(line, "put "); ok {
			path, text, found := strings.Cut(raw, " ")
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
