// The parser's command loop: one hex message per stdin line, one reply per stdout line.
package main

import (
	"encoding/binary"
	"encoding/hex"
	"errors"
	"fmt"
	"io"
	"os"
	"strings"
)

var (
	ErrPacked   = errors.New("packed")
	ErrTooBig   = errors.New("toobig")
	ErrChecksum = errors.New("checksum")
)

const (
	maxFirmware = 4096  // the longest value of type 7
	maxValue    = 1024  // the longest value of any other type
	maxDepth    = 4     // groups (types 8 and 9) may nest this deep
	maxUnpacked = 65536 // the unpacked size of all packed groups in one message together
)

// Field is one field of a row. A group (type 8 or 9) holds its row in Inner; any other field
// holds its value in Value.
type Field struct {
	Kind  byte
	Value []byte
	Inner []Field
	Group bool
}

// String prints a plain field as type:length:first eight bytes in hex, and a group as type:[inner].
func (f Field) String() string {
	if f.Group {
		parts := make([]string, len(f.Inner))
		for i, g := range f.Inner {
			parts[i] = g.String()
		}
		return fmt.Sprintf("%d:[%s]", f.Kind, strings.Join(parts, " "))
	}
	return fmt.Sprintf("%d:%d:%x", f.Kind, len(f.Value), f.Value[:min(len(f.Value), 8)])
}

// parser holds what one message needs across all its rows.
type parser struct {
	unpacked int // the declared unpacked size of every packed group seen so far
}

// copyBytes copies n bytes of buf starting at at. It reads at most MaxRead bytes at a time. The
// caller checks that the range lies inside buf.
func copyBytes(buf []byte, at, n int) ([]byte, error) {
	out := make([]byte, 0, n)
	for n > 0 {
		c := min(n, MaxRead)
		length, err := NewFieldLen(c)
		if err != nil {
			return nil, err
		}
		out = append(out, ReadBytes(buf, at, length)...)
		at += c
		n -= c
	}
	return out, nil
}

// readLength reads the length at buf[at] and returns it with the offset just past it. A byte
// below 128 is the length. A byte of 128 or more gives the count of length bytes in its low 7
// bits, which follow as a big-endian number.
func readLength(buf []byte, at, limit int) (int, int, error) {
	b := buf[at]
	if b < 128 {
		return int(b), at + 1, nil
	}
	k := int(b & 0x7f)
	if k < 1 || k > 4 {
		return 0, 0, ErrTooLong
	}
	n := 0
	for i := 1; i <= k; i++ {
		if at+i >= len(buf) {
			return 0, 0, ErrTruncated
		}
		n = n<<8 | int(buf[at+i])
	}
	if n > limit {
		return 0, 0, ErrTooLong
	}
	return n, at + 1 + k, nil
}

// varint reads a base-128 number at buf[at]: 7 bits per byte, lowest first, at most 4 bytes.
// It returns the number and the offset just past it.
func varint(buf []byte, at int) (int, int, bool) {
	v := 0
	for i := 0; i < 4 && at+i < len(buf); i++ {
		b := buf[at+i]
		v |= int(b&0x7f) << (7 * i)
		if b < 128 {
			return v, at + i + 1, true
		}
	}
	return 0, 0, false
}

// row parses a row of fields. level is how many groups enclose the row.
func (p *parser) row(buf []byte, level int) ([]Field, error) {
	var out []Field
	var sum uint32 // the sum of the bytes of this row before the current field
	for at := 0; at < len(buf); {
		start := at
		kind := buf[at]
		if kind == 0 || kind > 10 {
			return nil, ErrBadType
		}
		if (kind == 8 || kind == 9) && level >= maxDepth {
			return nil, ErrBadType
		}
		if at+1 >= len(buf) {
			return nil, ErrTruncated
		}
		limit := maxValue
		if kind == 7 {
			limit = maxFirmware
		}
		n, next, err := readLength(buf, at+1, limit)
		if err != nil {
			return nil, err
		}
		if kind == 10 && n != 4 {
			return nil, ErrChecksum
		}
		if n > len(buf)-next {
			return nil, ErrTruncated
		}
		value, err := copyBytes(buf, next, n)
		if err != nil {
			return nil, err
		}
		at = next + n

		switch kind {
		case 8, 9:
			body := value
			if kind == 9 {
				if body, err = p.unpack(value); err != nil {
					return nil, err
				}
			}
			inner, err := p.row(body, level+1)
			if err != nil {
				return nil, err
			}
			out = append(out, Field{Kind: kind, Inner: inner, Group: true})
		case 10:
			if binary.BigEndian.Uint32(value) != sum {
				return nil, ErrChecksum
			}
			out = append(out, Field{Kind: kind, Value: value})
		default:
			out = append(out, Field{Kind: kind, Value: value})
		}
		for _, c := range buf[start:at] {
			sum += uint32(c)
		}
	}
	return out, nil
}

// unpack expands the value of a packed group. The value starts with the unpacked size, then holds
// blocks until it ends: a plain block (first byte below 128) copies its first byte plus 1 bytes;
// a repeat block (first byte 128 or more) repeats the byte at distance d back, its low 7 bits plus
// 3 times, where d is a number that follows the block.
func (p *parser) unpack(value []byte) ([]byte, error) {
	size, pos, ok := varint(value, 0)
	if !ok {
		return nil, ErrPacked
	}
	p.unpacked += size
	if p.unpacked > maxUnpacked {
		return nil, ErrTooBig
	}
	out := make([]byte, 0, size)
	for pos < len(value) {
		b := value[pos]
		if b < 128 {
			c := int(b) + 1
			pos++
			if c > len(value)-pos || c > size-len(out) {
				return nil, ErrPacked
			}
			plain, err := copyBytes(value, pos, c)
			if err != nil {
				return nil, err
			}
			out = append(out, plain...)
			pos += c
			continue
		}
		c := int(b&0x7f) + 3
		dist, next, ok := varint(value, pos+1)
		if !ok || dist < 1 || dist > len(out) || c > size-len(out) {
			return nil, ErrPacked
		}
		pos = next
		for i := 0; i < c; i++ {
			out = append(out, out[len(out)-dist])
		}
	}
	if len(out) != size {
		return nil, ErrPacked
	}
	return out, nil
}

func reply(line string) string {
	b, err := hex.DecodeString(line)
	if err != nil {
		return "err hex"
	}
	var p parser
	fields, err := p.row(b, 0)
	if err != nil {
		return "err " + err.Error()
	}
	out := "ok"
	for _, f := range fields {
		out += " " + f.String()
	}
	return out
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
