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
	Inner []Field
}

// parse reads a message: a row of fields, each one type byte, one length byte (0 to 127), then
// the value.
func parse(buf []byte, depth int) ([]Field, error) {
	var out []Field
	at := 0
	for at < len(buf) {
		kind := buf[at]
		if kind == 0 || kind > 8 {
			return nil, ErrBadType
		}
		if len(buf)-at < 2 {
			return nil, ErrTruncated
		}
		n := int(buf[at+1])
		at += 2
		if n > 127 {
			count := n - 128
			if count == 0 || count > 4 {
				return nil, ErrTooLong
			}
			if count > len(buf)-at {
				return nil, ErrTruncated
			}
			n = 0
			for _, b := range buf[at : at+count] {
				n = n<<8 | int(b)
			}
			at += count
		}
		if n > 4096 || (kind != 7 && n > 1024) {
			return nil, ErrTooLong
		}
		if n > len(buf)-at {
			return nil, ErrTruncated
		}
		f := Field{Kind: kind}
		for done := 0; done < n; {
			length, err := NewFieldLen(min(n-done, MaxRead))
			if err != nil {
				return nil, err
			}
			f.Value = append(f.Value, ReadBytes(buf, at+done, length)...)
			done += length.n
		}
		if kind == 8 {
			if depth == 4 {
				return nil, ErrBadType
			}
			inner, err := parse(f.Value, depth+1)
			if err != nil {
				return nil, err
			}
			f.Inner = inner
		}
		out = append(out, f)
		at += n
	}
	return out, nil
}

// show prints each field as type:length:first eight bytes in hex.
func show(fields []Field) string {
	var out []string
	for _, f := range fields {
		if f.Kind == 8 {
			out = append(out, "8:["+show(f.Inner)+"]")
		} else {
			out = append(out, fmt.Sprintf("%d:%d:%x", f.Kind, len(f.Value), f.Value[:min(len(f.Value), 8)]))
		}
	}
	return strings.Join(out, " ")
}

func reply(line string) string {
	b, err := hex.DecodeString(line)
	if err != nil {
		return "err hex"
	}
	fields, err := parse(b, 0)
	if err != nil {
		return "err " + err.Error()
	}
	return "ok " + show(fields)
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
