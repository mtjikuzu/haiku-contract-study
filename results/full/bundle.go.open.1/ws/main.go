// The document store's command loop: one command per stdin line, one reply per stdout line.
package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

// reply is "ok" followed by okText, or "err" followed by the error's word.
func reply(okText string, err error) string {
	if err != nil {
		return "err " + err.Error()
	}
	return okText
}

func run(input string) string {
	root := "."
	var out strings.Builder
	for _, line := range strings.Split(input, "\n") {
		if r, ok := strings.CutPrefix(line, "root "); ok {
			root = r
		} else if path, ok := strings.CutPrefix(line, "get "); ok {
			text, err := GetDoc(root, path)
			fmt.Fprintln(&out, reply("ok "+strings.TrimSpace(text), err))
		} else if rest, ok := strings.CutPrefix(line, "put "); ok {
			path, text, ok := strings.Cut(rest, " ")
			if !ok {
				fmt.Fprintln(&out, "err command")
			} else {
				fmt.Fprintln(&out, reply("ok saved", PutDoc(root, path, text)))
			}
		} else if rest, ok := strings.CutPrefix(line, "link "); ok {
			path, target, ok := strings.Cut(rest, " ")
			if !ok {
				fmt.Fprintln(&out, "err command")
			} else {
				fmt.Fprintln(&out, reply("ok linked", LinkDoc(root, path, target)))
			}
		} else if rest, ok := strings.CutPrefix(line, "move "); ok {
			from, to, ok := strings.Cut(rest, " ")
			if !ok {
				fmt.Fprintln(&out, "err command")
			} else {
				fmt.Fprintln(&out, reply("ok moved", MoveDoc(root, from, to)))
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
