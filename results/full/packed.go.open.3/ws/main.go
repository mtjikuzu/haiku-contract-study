// The parser's command loop: one hex message per stdin line, one reply per stdout line.
package main

import (
	"encoding/hex"
	"fmt"
	"io"
	"os"
	"strings"
)

// show prints each field: type:length:first eight bytes in hex, or type:[fields] for a group.
func show(fields []Field) string {
	out := "ok"
	for _, f := range fields {
		out += " " + field(f)
	}
	return out
}

func field(f Field) string {
	if f.Kind == typeGroup || f.Kind == typePacked {
		parts := make([]string, 0, len(f.Inner))
		for _, in := range f.Inner {
			parts = append(parts, field(in))
		}
		return fmt.Sprintf("%d:[%s]", f.Kind, strings.Join(parts, " "))
	}
	return fmt.Sprintf("%d:%d:%x", f.Kind, len(f.Value), f.Value[:min(len(f.Value), 8)])
}

func reply(line string) string {
	b, err := hex.DecodeString(line)
	if err != nil {
		return "err hex"
	}
	fields, err := parse(b)
	if err != nil {
		return "err " + err.Error()
	}
	return show(fields)
}

func main() {
	input, err := io.ReadAll(os.Stdin)
	if err != nil {
		os.Exit(1)
	}
	for _, line := range strings.Split(string(input), "\n") {
		if line != "" {
			fmt.Println(reply(line))
		}
	}
}
