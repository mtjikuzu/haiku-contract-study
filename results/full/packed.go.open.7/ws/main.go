// The parser's command loop: one hex message per stdin line, one reply per stdout line.
package main

import (
	"encoding/binary"
	"encoding/hex"
	"fmt"
	"io"
	"os"
	"strings"
)

// Field is one field of a row. A group (type 8) or packed group (type 9) keeps its row in Inner.
type Field struct {
	Kind  byte
	Value []byte
	Inner []Field
}

const (
	maxGroupDepth = 4     // groups may nest this many levels deep
	maxUnpacked   = 65536 // unpacked bytes allowed over all packed groups in one message
)

// parser holds what must be counted across one whole message.
type parser struct {
	unpacked int // bytes stated by the packed groups so far
}

// row reads a row of fields. groups is how many groups enclose this row.
func (p *parser) row(buf []byte, groups int) ([]Field, error) {
	var out []Field
	at := 0
	var sum uint32 // sum of buf[:sumAt], for checksums
	sumAt := 0
	for at < len(buf) {
		kind := buf[at]
		if kind == 0 || kind > 10 {
			return nil, ErrBadType
		}
		if (kind == 8 || kind == 9) && groups >= maxGroupDepth {
			return nil, ErrBadType
		}
		if len(buf)-at < 2 {
			return nil, ErrTruncated
		}
		n, next, err := readLength(buf, at+1)
		if err != nil {
			return nil, err
		}
		if n > MaxValue(kind) {
			return nil, ErrTooLong
		}
		if n > len(buf)-next {
			return nil, ErrTruncated
		}
		length, err := NewFieldLen(kind, n)
		if err != nil {
			return nil, err
		}
		value := ReadBytes(buf, next, length)

		switch kind {
		case 8:
			inner, err := p.row(value, groups+1)
			if err != nil {
				return nil, err
			}
			out = append(out, Field{Kind: kind, Inner: inner})
		case 9:
			data, err := p.unpack(value)
			if err != nil {
				return nil, err
			}
			inner, err := p.row(data, groups+1)
			if err != nil {
				return nil, err
			}
			out = append(out, Field{Kind: kind, Inner: inner})
		case 10:
			if n != 4 {
				return nil, ErrChecksum
			}
			for ; sumAt < at; sumAt++ {
				sum += uint32(buf[sumAt])
			}
			if binary.BigEndian.Uint32(value) != sum {
				return nil, ErrChecksum
			}
			out = append(out, Field{Kind: kind, Value: value})
		default:
			out = append(out, Field{Kind: kind, Value: value})
		}
		at = next + n
	}
	return out, nil
}

// readLength reads the length at buf[at]. A byte below 128 is the length. Otherwise its low 7
// bits count the big-endian length bytes that follow (1 to 4). It returns the length and the
// index just past it.
func readLength(buf []byte, at int) (int, int, error) {
	b := buf[at]
	if b < 128 {
		return int(b), at + 1, nil
	}
	k := int(b & 0x7f)
	if k < 1 || k > 4 {
		return 0, 0, ErrTooLong
	}
	if len(buf)-(at+1) < k {
		return 0, 0, ErrTruncated
	}
	n := 0
	for _, c := range buf[at+1 : at+1+k] {
		n = n<<8 | int(c)
	}
	return n, at + 1 + k, nil
}

// varint reads a base-128 number at buf[at]: 7 bits per byte, lowest first, the top bit set on
// every byte but the last, at most 4 bytes.
func varint(buf []byte, at int) (int, int, bool) {
	v := 0
	for i := 0; i < 4; i++ {
		if at >= len(buf) {
			return 0, 0, false
		}
		c := buf[at]
		at++
		v |= int(c&0x7f) << (7 * i)
		if c < 128 {
			return v, at, true
		}
	}
	return 0, 0, false
}

// unpack expands the value of a packed group into its unpacked bytes.
func (p *parser) unpack(value []byte) ([]byte, error) {
	size, at, ok := varint(value, 0)
	if !ok {
		return nil, ErrPacked
	}
	// Counted from the stated size, before any block is looked at.
	if size > maxUnpacked-p.unpacked {
		return nil, ErrTooBig
	}
	p.unpacked += size
	out := make([]byte, 0, size)
	for at < len(value) {
		b := value[at]
		at++
		if b < 128 {
			n := int(b) + 1
			if n > len(value)-at || n > size-len(out) {
				return nil, ErrPacked
			}
			out = append(out, value[at:at+n]...)
			at += n
			continue
		}
		count := int(b&0x7f) + 3
		dist, next, ok := varint(value, at)
		if !ok || dist < 1 || dist > len(out) || count > size-len(out) {
			return nil, ErrPacked
		}
		at = next
		for i := 0; i < count; i++ { // byte by byte, so a repeat may run into its own output
			out = append(out, out[len(out)-dist])
		}
	}
	if len(out) != size {
		return nil, ErrPacked
	}
	return out, nil
}

// String prints a field: type:length:first eight bytes in hex, or type:[inner fields] for a group.
func (f Field) String() string {
	if f.Kind == 8 || f.Kind == 9 {
		parts := make([]string, len(f.Inner))
		for i, in := range f.Inner {
			parts[i] = in.String()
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
	p := &parser{}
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
