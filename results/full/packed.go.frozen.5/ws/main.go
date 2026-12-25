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

// Errors beyond the contract's.
var (
	ErrPacked   = errors.New("packed")
	ErrTooBig   = errors.New("toobig")
	ErrChecksum = errors.New("checksum")
)

const (
	maxField      = 1024  // longest value of any type but firmware
	maxFirmware   = 4096  // longest value of type 7
	maxGroupDepth = 4     // groups may nest this deep
	maxUnpacked   = 65536 // unpacked bytes of all packed groups in one message
	headBytes     = 8     // bytes of a value shown in a reply
)

type Field struct {
	Kind  byte
	Group bool // types 8 and 9: the value is a row of fields in Inner
	Inner []Field
	Len   int    // length of the value
	Head  []byte // first eight bytes of the value
}

// fits reports whether n bytes starting at at lie inside buf.
func fits(buf []byte, at, n int) bool {
	return at >= 0 && n >= 0 && n <= len(buf)-at
}

// bytesAt copies n bytes of buf from at, one read of at most MaxRead bytes at a time.
// The range must lie inside buf.
func bytesAt(buf []byte, at, n int) []byte {
	var out []byte
	for n > 0 {
		k := min(n, MaxRead)
		length, err := NewFieldLen(k)
		if err != nil {
			panic(err) // k never exceeds MaxRead
		}
		out = append(out, ReadBytes(buf, at, length)...)
		at += k
		n -= k
	}
	return out
}

// sumOf adds up n bytes of buf from at.
func sumOf(buf []byte, at, n int) uint32 {
	var s uint32
	for _, b := range bytesAt(buf, at, n) {
		s += uint32(b)
	}
	return s
}

// number reads a base-128 number at at: 7 bits per byte, lowest first, the top bit set on every
// byte but the last, at most four bytes. It returns the number and the position after it.
func number(buf []byte, at int) (int, int, bool) {
	n := 0
	for i := 0; i < 4; i++ {
		if !fits(buf, at+i, 1) {
			return 0, 0, false
		}
		b := bytesAt(buf, at+i, 1)[0]
		n |= int(b&127) << (7 * i)
		if b < 128 {
			return n, at + i + 1, true
		}
	}
	return 0, 0, false
}

// parser keeps what must hold across the whole message.
type parser struct {
	unpacked int // unpacked bytes stated by the packed groups so far
}

// row parses a row of fields. depth is how many groups enclose the row.
func (p *parser) row(buf []byte, depth int) ([]Field, error) {
	var out []Field
	at := 0
	var sum uint32 // sum of the bytes before summed in this row
	summed := 0
	for at < len(buf) {
		kind := bytesAt(buf, at, 1)[0]
		if kind == 0 || kind > 10 {
			return nil, ErrBadType
		}
		if (kind == 8 || kind == 9) && depth >= maxGroupDepth {
			return nil, ErrBadType
		}
		if !fits(buf, at+1, 1) {
			return nil, ErrTruncated
		}
		hdr, n := 2, int(bytesAt(buf, at+1, 1)[0])
		if n >= 128 {
			k := n & 127
			if k < 1 || k > 4 {
				return nil, ErrTooLong
			}
			if !fits(buf, at+2, k) {
				return nil, ErrTruncated
			}
			n = 0
			for _, b := range bytesAt(buf, at+2, k) {
				n = n<<8 | int(b)
			}
			hdr = 2 + k
		}
		limit := maxField
		if kind == 7 {
			limit = maxFirmware
		}
		if n > limit {
			return nil, ErrTooLong
		}
		value := at + hdr
		if !fits(buf, value, n) {
			return nil, ErrTruncated
		}

		var f Field
		switch kind {
		case 8:
			inner, err := p.row(bytesAt(buf, value, n), depth+1)
			if err != nil {
				return nil, err
			}
			f = Field{Kind: 8, Group: true, Inner: inner}
		case 9:
			unpacked, err := p.unpack(bytesAt(buf, value, n))
			if err != nil {
				return nil, err
			}
			inner, err := p.row(unpacked, depth+1)
			if err != nil {
				return nil, err
			}
			f = Field{Kind: 9, Group: true, Inner: inner}
		case 10:
			if n != 4 {
				return nil, ErrChecksum
			}
			sum += sumOf(buf, summed, at-summed)
			summed = at
			if sum != binary.BigEndian.Uint32(bytesAt(buf, value, 4)) {
				return nil, ErrChecksum
			}
			f = Field{Kind: 10, Len: 4, Head: bytesAt(buf, value, 4)}
		default:
			f = Field{Kind: kind, Len: n, Head: bytesAt(buf, value, min(n, headBytes))}
		}
		out = append(out, f)
		at = value + n
	}
	return out, nil
}

// unpack expands the value of a packed group into its unpacked bytes.
func (p *parser) unpack(v []byte) ([]byte, error) {
	size, at, ok := number(v, 0)
	if !ok {
		return nil, ErrPacked
	}
	// The total goes by the stated size, whatever the blocks hold.
	p.unpacked += size
	if p.unpacked > maxUnpacked {
		return nil, ErrTooBig
	}
	out := make([]byte, 0, size)
	for at < len(v) {
		b := bytesAt(v, at, 1)[0]
		if b < 128 {
			n := int(b) + 1
			if !fits(v, at+1, n) || len(out)+n > size {
				return nil, ErrPacked
			}
			out = append(out, bytesAt(v, at+1, n)...)
			at += 1 + n
			continue
		}
		n := int(b&127) + 3
		dist, next, ok := number(v, at+1)
		if !ok || dist < 1 || dist > len(out) || len(out)+n > size {
			return nil, ErrPacked
		}
		// Copy n bytes from dist back. Each piece is at most dist bytes, so it only reads bytes
		// already in out, even when the repeat runs into the bytes it is producing.
		for n > 0 {
			k := min(n, dist)
			out = append(out, bytesAt(out, len(out)-dist, k)...)
			n -= k
		}
		at = next
	}
	if len(out) != size {
		return nil, ErrPacked
	}
	return out, nil
}

// render prints fields as type:length:first eight bytes in hex, and groups as type:[...].
func render(fields []Field) string {
	parts := make([]string, 0, len(fields))
	for _, f := range fields {
		if f.Group {
			parts = append(parts, fmt.Sprintf("%d:[%s]", f.Kind, render(f.Inner)))
		} else {
			parts = append(parts, fmt.Sprintf("%d:%d:%x", f.Kind, f.Len, f.Head))
		}
	}
	return strings.Join(parts, " ")
}

func reply(line string) string {
	b, err := hex.DecodeString(line)
	if err != nil {
		return "err hex"
	}
	p := &parser{}
	fields, err := p.row(b, 0)
	if err != nil {
		return "err " + err.Error()
	}
	out := "ok"
	if s := render(fields); s != "" {
		out += " " + s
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
