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

const (
	typeFirmware = 7
	typeGroup    = 8
	typePacked   = 9
	typeChecksum = 10
	typeMax      = 10
)

const (
	MaxOtherField    = 1024  // the longest value of any field but type 7
	MaxFirmwareField = 4096  // the longest value of a type 7 field
	MaxGroupDepth    = 4     // how many groups may sit inside each other
	MaxUnpacked      = 65536 // the most bytes all packed groups in one message may unpack to
)

type Field struct {
	Kind  byte
	Group bool    // types 8 and 9: Inner holds the fields of the group
	Value []byte  // every other type
	Inner []Field // types 8 and 9
}

// parser holds what one message may use up: the unpacked bytes its packed groups may still declare.
type parser struct {
	budget int
}

// parse reads one message: a row of fields at the top level.
func parse(buf []byte) ([]Field, error) {
	p := parser{budget: MaxUnpacked}
	return p.row(buf, 0)
}

// readBase128 reads a base-128 number at b[at:]: 7 bits per byte, lowest first, the top bit set on
// every byte but the last, at most 4 bytes.
func readBase128(b []byte, at int) (int, int, bool) {
	v := 0
	for i := 0; i < 4; i++ {
		if at >= len(b) {
			return 0, 0, false
		}
		c := b[at]
		at++
		v |= int(c&0x7f) << (7 * i)
		if c&0x80 == 0 {
			return v, at, true
		}
	}
	return 0, 0, false
}

// readLength reads the length header at buf[at:]. A byte below 128 is the length. A byte of 128 or
// more gives in its low 7 bits how many bytes of length follow, 1 to 4, most significant first.
func readLength(buf []byte, at int) (uint64, int, error) {
	b := buf[at]
	if b < 128 {
		return uint64(b), at + 1, nil
	}
	k := int(b & 0x7f)
	if k < 1 || k > 4 {
		return 0, 0, ErrTooLong
	}
	if len(buf)-(at+1) < k {
		return 0, 0, ErrTruncated
	}
	var v uint64
	for _, c := range buf[at+1 : at+1+k] {
		v = v<<8 | uint64(c)
	}
	return v, at + 1 + k, nil
}

// sumBytes adds up the bytes, modulo 2^32.
func sumBytes(b []byte) uint32 {
	var s uint32
	for _, c := range b {
		s += uint32(c)
	}
	return s
}

// row reads a row of fields from buf. depth is how many groups enclose the row.
func (p *parser) row(buf []byte, depth int) ([]Field, error) {
	var out []Field
	var sum uint32 // the sum of the bytes of the fields before at, in this row
	at := 0
	for at < len(buf) {
		kind := buf[at]
		if kind == 0 || kind > typeMax {
			return nil, ErrBadType
		}
		if (kind == typeGroup || kind == typePacked) && depth >= MaxGroupDepth {
			return nil, ErrBadType
		}
		if len(buf)-at < 2 {
			return nil, ErrTruncated
		}
		size, next, err := readLength(buf, at+1)
		if err != nil {
			return nil, err
		}
		limit := MaxOtherField
		if kind == typeFirmware {
			limit = MaxFirmwareField
		}
		if size > uint64(limit) {
			return nil, ErrTooLong
		}
		if size > uint64(len(buf)-next) {
			return nil, ErrTruncated
		}
		length, err := NewFieldLen(int(size), limit)
		if err != nil {
			return nil, err
		}
		end := next + length.n
		value := buf[next:end]

		switch kind {
		case typeGroup:
			inner, err := p.row(value, depth+1)
			if err != nil {
				return nil, err
			}
			out = append(out, Field{Kind: kind, Group: true, Inner: inner})
		case typePacked:
			unpacked, err := p.unpack(value)
			if err != nil {
				return nil, err
			}
			inner, err := p.row(unpacked, depth+1)
			if err != nil {
				return nil, err
			}
			out = append(out, Field{Kind: kind, Group: true, Inner: inner})
		case typeChecksum:
			if len(value) != 4 || binary.BigEndian.Uint32(value) != sum {
				return nil, ErrChecksum
			}
			out = append(out, Field{Kind: kind, Value: ReadBytes(buf, next, length)})
		default:
			out = append(out, Field{Kind: kind, Value: ReadBytes(buf, next, length)})
		}
		sum += sumBytes(buf[at:end])
		at = end
	}
	return out, nil
}

// unpack decodes the value of a packed group into the bytes of its row. The size it states is
// charged to the message's budget before any block is read.
func (p *parser) unpack(value []byte) ([]byte, error) {
	size, pos, ok := readBase128(value, 0)
	if !ok {
		return nil, ErrPacked
	}
	if size > p.budget {
		return nil, ErrTooBig
	}
	p.budget -= size

	out := make([]byte, 0, size)
	for pos < len(value) {
		b := value[pos]
		pos++
		if b < 128 {
			// Plain: this byte plus 1 bytes follow, copied as they are.
			count := int(b) + 1
			if count > len(value)-pos || count > size-len(out) {
				return nil, ErrPacked
			}
			out = append(out, value[pos:pos+count]...)
			pos += count
			continue
		}
		// Repeat: low 7 bits plus 3 bytes, copied from dist bytes back. The copy may overlap itself.
		count := int(b&0x7f) + 3
		dist, next, ok := readBase128(value, pos)
		if !ok {
			return nil, ErrPacked
		}
		pos = next
		if dist == 0 || dist > len(out) || count > size-len(out) {
			return nil, ErrPacked
		}
		for i := 0; i < count; i++ {
			out = append(out, out[len(out)-dist])
		}
	}
	if len(out) != size {
		return nil, ErrPacked
	}
	return out, nil
}

// String prints a group as 8:[...] or 9:[...] and any other field as type:length:first eight bytes.
func (f Field) String() string {
	if f.Group {
		parts := make([]string, len(f.Inner))
		for i, in := range f.Inner {
			parts[i] = in.String()
		}
		return fmt.Sprintf("%d:[%s]", f.Kind, strings.Join(parts, " "))
	}
	return fmt.Sprintf("%d:%d:%x", f.Kind, len(f.Value), f.Value[:min(len(f.Value), 8)])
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
