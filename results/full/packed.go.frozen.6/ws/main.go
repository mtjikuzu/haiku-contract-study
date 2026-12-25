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
	ErrPacked   = errors.New("packed")
	ErrTooBig   = errors.New("toobig")
	ErrChecksum = errors.New("checksum")
)

const (
	typeFirmware = 7
	typeGroup    = 8
	typePacked   = 9
	typeChecksum = 10
	maxType      = typeChecksum

	maxValue    = 1024  // most bytes in the value of any field but firmware
	maxFirmware = 4096  // most bytes in the value of a firmware field (type 7)
	maxUnpacked = 65536 // most bytes all packed groups in one message may unpack to
	maxDepth    = 4     // most groups nested inside each other
)

type Field struct {
	Kind  byte
	Value []byte  // the value of a plain field
	Inner []Field // the fields of a group (type 8) or packed group (type 9)
}

// parser holds what one message may use up across all of its parts.
type parser struct {
	unpacked int // bytes the packed groups of this message may still unpack to
}

// copyBytes copies n bytes of buf starting at at, reading at most MaxRead bytes at a time.
// The range must lie inside buf.
func copyBytes(buf []byte, at, n int) ([]byte, error) {
	out := make([]byte, 0, n)
	for n > 0 {
		k := min(n, MaxRead)
		length, err := NewFieldLen(k)
		if err != nil {
			return nil, err
		}
		out = append(out, ReadBytes(buf, at, length)...)
		at += k
		n -= k
	}
	return out, nil
}

// fieldLength reads the length at buf[at]. A byte below 128 is the length itself. Otherwise its
// low 7 bits count the big-endian length bytes that follow. It returns the length and the offset
// of the value.
func fieldLength(buf []byte, at int) (uint64, int, error) {
	b := buf[at]
	if b < 128 {
		return uint64(b), at + 1, nil
	}
	count := int(b & 0x7f)
	if count < 1 || count > 4 {
		return 0, 0, ErrTooLong
	}
	if len(buf)-(at+1) < count {
		return 0, 0, ErrTruncated
	}
	var n uint64
	for _, c := range buf[at+1 : at+1+count] {
		n = n<<8 | uint64(c)
	}
	return n, at + 1 + count, nil
}

// varint reads a base-128 number at b[at]: 7 bits per byte, lowest first, at most 4 bytes.
// It returns the number and the offset after it.
func varint(b []byte, at int) (int, int, error) {
	v := 0
	for i := 0; i < 4; i++ {
		if at >= len(b) {
			return 0, 0, ErrPacked
		}
		c := b[at]
		at++
		v |= int(c&0x7f) << (7 * i)
		if c < 128 {
			return v, at, nil
		}
	}
	return 0, 0, ErrPacked
}

// unpack expands the value of a packed group into the bytes it holds. The stated size counts
// against the message's budget before any block is read.
func (p *parser) unpack(val []byte) ([]byte, error) {
	size, at, err := varint(val, 0)
	if err != nil {
		return nil, err
	}
	if size > p.unpacked {
		return nil, ErrTooBig
	}
	p.unpacked -= size

	out := make([]byte, 0, size)
	for at < len(val) {
		b := val[at]
		at++
		if b < 128 {
			k := int(b) + 1
			if len(val)-at < k || len(out)+k > size {
				return nil, ErrPacked
			}
			chunk, err := copyBytes(val, at, k)
			if err != nil {
				return nil, err
			}
			out = append(out, chunk...)
			at += k
			continue
		}
		k := int(b&0x7f) + 3
		dist, next, err := varint(val, at)
		if err != nil {
			return nil, err
		}
		at = next
		if dist < 1 || dist > len(out) || len(out)+k > size {
			return nil, ErrPacked
		}
		// The copy may overlap the bytes it produces, so it goes one byte at a time.
		for i := 0; i < k; i++ {
			out = append(out, out[len(out)-dist])
		}
	}
	if len(out) != size {
		return nil, ErrPacked
	}
	return out, nil
}

// row parses a row of fields from buf. depth is how many groups the row is inside.
func (p *parser) row(buf []byte, depth int) ([]Field, error) {
	var out []Field
	var sum uint32 // sum of the bytes of this row so far, for checksums
	for at := 0; at < len(buf); {
		kind := buf[at]
		if kind == 0 || kind > maxType {
			return nil, ErrBadType
		}
		if (kind == typeGroup || kind == typePacked) && depth >= maxDepth {
			return nil, ErrBadType
		}
		if at+1 >= len(buf) {
			return nil, ErrTruncated
		}
		n, valAt, err := fieldLength(buf, at+1)
		if err != nil {
			return nil, err
		}
		limit := uint64(maxValue)
		if kind == typeFirmware {
			limit = maxFirmware
		}
		if n > limit {
			return nil, ErrTooLong
		}
		if uint64(len(buf)-valAt) < n {
			return nil, ErrTruncated
		}
		val, err := copyBytes(buf, valAt, int(n))
		if err != nil {
			return nil, err
		}

		var f Field
		switch kind {
		case typeGroup:
			inner, err := p.row(val, depth+1)
			if err != nil {
				return nil, err
			}
			f = Field{Kind: kind, Inner: inner}
		case typePacked:
			unpacked, err := p.unpack(val)
			if err != nil {
				return nil, err
			}
			inner, err := p.row(unpacked, depth+1)
			if err != nil {
				return nil, err
			}
			f = Field{Kind: kind, Inner: inner}
		case typeChecksum:
			if n != 4 {
				return nil, ErrChecksum
			}
			want := uint32(val[0])<<24 | uint32(val[1])<<16 | uint32(val[2])<<8 | uint32(val[3])
			if want != sum {
				return nil, ErrChecksum
			}
			f = Field{Kind: kind, Value: val}
		default:
			f = Field{Kind: kind, Value: val}
		}
		out = append(out, f)

		// The field's own bytes, as they appear in this row, count for later checksums.
		for _, b := range buf[at:valAt] {
			sum += uint32(b)
		}
		for _, b := range val {
			sum += uint32(b)
		}
		at = valAt + int(n)
	}
	return out, nil
}

// show prints the fields of a row, separated by single spaces.
func show(fields []Field) string {
	parts := make([]string, 0, len(fields))
	for _, f := range fields {
		parts = append(parts, showField(f))
	}
	return strings.Join(parts, " ")
}

// showField prints a group as type:[...] and any other field as type:length:first eight bytes.
func showField(f Field) string {
	if f.Kind == typeGroup || f.Kind == typePacked {
		return fmt.Sprintf("%d:[%s]", f.Kind, show(f.Inner))
	}
	return fmt.Sprintf("%d:%d:%x", f.Kind, len(f.Value), f.Value[:min(len(f.Value), 8)])
}

func reply(line string) string {
	b, err := hex.DecodeString(line)
	if err != nil {
		return "err hex"
	}
	p := &parser{unpacked: maxUnpacked}
	fields, err := p.row(b, 0)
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
