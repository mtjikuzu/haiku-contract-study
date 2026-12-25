// The parser's command loop: one hex message per stdin line, one reply per stdout line.
package main

import (
	"encoding/hex"
	"errors"
	"fmt"
	"io"
	"os"
	"strings"
)

var (
	ErrChecksum = errors.New("checksum")
	ErrPacked   = errors.New("packed")
	ErrTooBig   = errors.New("toobig")
)

const (
	maxValue    = 1024  // longest value of any type but firmware
	maxFirmware = 4096  // longest value of type 7
	maxUnpacked = 65536 // most bytes all packed groups in one message may unpack to
	maxNest     = 4     // most groups one inside another
	showLen     = 8     // bytes of a value shown in a reply
)

type Field struct {
	Kind byte
	Len  int     // length of the value
	Head []byte  // first eight bytes of the value (not used for groups)
	Kids []Field // fields of a group, types 8 and 9
}

// String prints a field as type:length:head, or as type:[fields] for a group.
func (f Field) String() string {
	if f.Kind == 8 || f.Kind == 9 {
		parts := make([]string, len(f.Kids))
		for i, k := range f.Kids {
			parts[i] = k.String()
		}
		return fmt.Sprintf("%d:[%s]", f.Kind, strings.Join(parts, " "))
	}
	return fmt.Sprintf("%d:%d:%x", f.Kind, f.Len, f.Head)
}

type parser struct {
	unpacked int // total size stated by the packed groups so far
}

// parse reads a message: a row of fields.
func parse(buf []byte) ([]Field, error) {
	p := &parser{}
	return p.row(buf, 0)
}

// header reads the length of a field of the given kind, whose length byte is at buf[at]. It
// returns the length and where the value starts.
func header(kind byte, buf []byte, at int) (int, int, error) {
	if at >= len(buf) {
		return 0, 0, ErrTruncated
	}
	b := buf[at]
	at++
	n := int(b)
	if b >= 128 {
		k := int(b & 0x7f)
		if k < 1 || k > 4 {
			return 0, 0, ErrTooLong
		}
		if len(buf)-at < k {
			return 0, 0, ErrTruncated
		}
		n = 0
		for _, c := range buf[at : at+k] {
			n = n<<8 | int(c)
		}
		at += k
	}
	limit := maxValue
	if kind == 7 {
		limit = maxFirmware
	}
	if n > limit {
		return 0, 0, ErrTooLong
	}
	if n > len(buf)-at {
		return 0, 0, ErrTruncated
	}
	return n, at, nil
}

// head copies the first eight bytes of a value (or all of it, if shorter).
func head(buf []byte, at, n int) ([]byte, error) {
	length, err := NewFieldLen(min(n, showLen))
	if err != nil {
		return nil, err
	}
	return ReadBytes(buf, at, length), nil
}

// row parses a row of fields. nest is how many groups enclose the row.
func (p *parser) row(buf []byte, nest int) ([]Field, error) {
	var out []Field
	var sum uint64 // sum of the bytes of this row before the current field
	at := 0
	for at < len(buf) {
		start := at
		kind := buf[at]
		if kind == 0 || kind > 10 {
			return nil, ErrBadType
		}
		if (kind == 8 || kind == 9) && nest == maxNest {
			return nil, ErrBadType
		}
		n, val, err := header(kind, buf, at+1)
		if err != nil {
			return nil, err
		}
		body := buf[val : val+n]
		f := Field{Kind: kind, Len: n}
		switch kind {
		case 8:
			f.Kids, err = p.row(body, nest+1)
		case 9:
			f.Kids, err = p.packed(body, nest+1)
		case 10:
			if n != 4 {
				return nil, ErrChecksum
			}
			f.Head, err = head(buf, val, n)
			if err != nil {
				return nil, err
			}
			var want uint64
			for _, c := range f.Head {
				want = want<<8 | uint64(c)
			}
			if sum != want {
				return nil, ErrChecksum
			}
		default:
			f.Head, err = head(buf, val, n)
		}
		if err != nil {
			return nil, err
		}
		out = append(out, f)
		at = val + n
		for _, c := range buf[start:at] {
			sum += uint64(c)
		}
	}
	return out, nil
}

// base128 reads a number of at most 4 bytes at buf[at]: 7 bits per byte, lowest first, the top
// bit set on every byte but the last. It returns the number and where it ends.
func base128(buf []byte, at int) (int, int, bool) {
	v := 0
	for i := 0; i < 4; i++ {
		if at >= len(buf) {
			return 0, 0, false
		}
		b := buf[at]
		at++
		v |= int(b&0x7f) << (7 * i)
		if b < 128 {
			return v, at, true
		}
	}
	return 0, 0, false
}

// packed unpacks a packed group and parses the unpacked bytes as a row.
func (p *parser) packed(val []byte, nest int) ([]Field, error) {
	size, at, ok := base128(val, 0)
	if !ok {
		return nil, ErrPacked
	}
	p.unpacked += size
	if p.unpacked > maxUnpacked {
		return nil, ErrTooBig
	}
	out := make([]byte, 0, size)
	for at < len(val) {
		b := val[at]
		at++
		if b < 128 {
			cnt := int(b) + 1
			if cnt > len(val)-at || cnt > size-len(out) {
				return nil, ErrPacked
			}
			length, err := NewFieldLen(cnt)
			if err != nil {
				return nil, ErrPacked
			}
			out = append(out, ReadBytes(val, at, length)...)
			at += cnt
		} else {
			cnt := int(b&0x7f) + 3
			dist, next, ok := base128(val, at)
			if !ok {
				return nil, ErrPacked
			}
			at = next
			if dist < 1 || dist > len(out) || cnt > size-len(out) {
				return nil, ErrPacked
			}
			for i := 0; i < cnt; i++ {
				out = append(out, out[len(out)-dist])
			}
		}
	}
	if len(out) != size {
		return nil, ErrPacked
	}
	return p.row(out, nest)
}

func show(fields []Field) string {
	out := "ok"
	for _, f := range fields {
		out += " " + f.String()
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
