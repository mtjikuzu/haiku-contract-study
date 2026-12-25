// The parser's command loop: one hex message per stdin line, one reply per stdout line.
package main

import (
	"encoding/hex"
	"fmt"
	"io"
	"os"
	"strings"
)

type Field struct {
	Kind  byte
	Value []byte
}

// parse reads a message: a row of fields, each one type byte, one length byte (0 to 127), then
// the value.
func parse(buf []byte) ([]Field, error) {
	var out []Field
	at := 0
	for at < len(buf) {
		kind := buf[at]
		if kind == 0 || kind > 7 {
			return nil, ErrBadType
		}
		if len(buf)-at < 2 {
			return nil, ErrTruncated
		}
		n := int(buf[at+1])
		at += 2
		if n > 127 {
			return nil, ErrTooLong
		}
		if n > len(buf)-at {
			return nil, ErrTruncated
		}
		length, err := NewFieldLen(n)
		if err != nil {
			return nil, err
		}
		out = append(out, Field{kind, ReadBytes(buf, at, length)})
		at += n
	}
	return out, nil
}

// show prints each field as type:length:first eight bytes in hex.
func show(fields []Field) string {
	out := "ok"
	for _, f := range fields {
		out += fmt.Sprintf(" %d:%d:%x", f.Kind, len(f.Value), f.Value[:min(len(f.Value), 8)])
	}
	return out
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
