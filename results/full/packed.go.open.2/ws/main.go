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

// Field is one field of a row. A scalar field keeps its value. A group (type 8, or a packed
// group, type 9) keeps the row of fields inside it.
type Field struct {
	Kind  byte
	Value []byte
	Inner []Field
}

// budget counts the bytes all packed groups of one message may still unpack to.
type budget struct{ unpacked int }

// readLength reads a length at buf[at]. A byte below 128 is the length. A byte of 128 or more
// has its low 7 bits as the count of length bytes that follow (1 to 4), most significant first.
// It returns the length and the index after it.
func readLength(buf []byte, at int) (uint64, int, error) {
	if at >= len(buf) {
		return 0, 0, ErrTruncated
	}
	lb := buf[at]
	at++
	if lb < 128 {
		return uint64(lb), at, nil
	}
	count := int(lb & 0x7f)
	if count < 1 || count > 4 {
		return 0, 0, ErrTooLong
	}
	if len(buf)-at < count {
		return 0, 0, ErrTruncated
	}
	var n uint64
	for _, c := range buf[at : at+count] {
		n = n<<8 | uint64(c)
	}
	return n, at + count, nil
}

// readBase128 reads a base-128 number at buf[at]: 7 bits per byte, lowest first, the top bit set
// on every byte but the last, at most 4 bytes.
func readBase128(buf []byte, at int) (int, int, bool) {
	n := 0
	for i := 0; i < 4; i++ {
		if at >= len(buf) {
			return 0, 0, false
		}
		c := buf[at]
		at++
		n |= int(c&0x7f) << (7 * i)
		if c < 128 {
			return n, at, true
		}
	}
	return 0, 0, false
}

// parseRow reads a row of fields from buf, which is the whole message or the value of a group.
// depth is how many groups enclose buf.
func parseRow(buf []byte, depth int, b *budget) ([]Field, error) {
	var out []Field
	at := 0
	for at < len(buf) {
		start := at
		kind := buf[at]
		if kind == 0 || kind > 10 {
			return nil, ErrBadType
		}
		if (kind == 8 || kind == 9) && depth+1 > MaxDepth {
			return nil, ErrBadType
		}
		length, next, err := readLength(buf, at+1)
		if err != nil {
			return nil, err
		}
		at = next
		if kind == 10 && length != 4 {
			return nil, ErrChecksum
		}
		limit := uint64(MaxValue)
		if kind == 7 {
			limit = MaxFirmware
		}
		if length > limit {
			return nil, ErrTooLong
		}
		n := int(length)
		if n > len(buf)-at {
			return nil, ErrTruncated
		}
		fl, err := NewFieldLen(n)
		if err != nil {
			return nil, err
		}
		valueAt := at
		at += n

		switch kind {
		case 8:
			inner, err := parseRow(buf[valueAt:at], depth+1, b)
			if err != nil {
				return nil, err
			}
			out = append(out, Field{Kind: kind, Inner: inner})
		case 9:
			inner, err := unpack(buf[valueAt:at], depth+1, b)
			if err != nil {
				return nil, err
			}
			out = append(out, Field{Kind: kind, Inner: inner})
		case 10:
			// The checksum covers the bytes before this field in the same row.
			var sum uint32
			for _, c := range buf[:start] {
				sum += uint32(c)
			}
			if sum != binary.BigEndian.Uint32(buf[valueAt:at]) {
				return nil, ErrChecksum
			}
			out = append(out, Field{Kind: kind, Value: ReadBytes(buf, valueAt, fl)})
		default:
			out = append(out, Field{Kind: kind, Value: ReadBytes(buf, valueAt, fl)})
		}
	}
	return out, nil
}

// unpack decodes a packed group's value into its unpacked bytes and parses those as a row.
// depth is the depth of the row inside the group.
func unpack(value []byte, depth int, b *budget) ([]Field, error) {
	size, pos, ok := readBase128(value, 0)
	if !ok {
		return nil, ErrPacked
	}
	// The budget goes by the size the group states, even when its blocks turn out bad.
	b.unpacked += size
	if b.unpacked > MaxUnpacked {
		return nil, ErrTooBig
	}
	out := make([]byte, 0, size)
	for pos < len(value) {
		c := value[pos]
		pos++
		if c < 128 {
			k := int(c) + 1
			if k > len(value)-pos || len(out)+k > size {
				return nil, ErrPacked
			}
			out = append(out, value[pos:pos+k]...)
			pos += k
			continue
		}
		k := int(c&0x7f) + 3
		dist, next, ok := readBase128(value, pos)
		if !ok {
			return nil, ErrPacked
		}
		pos = next
		if dist < 1 || dist > len(out) || len(out)+k > size {
			return nil, ErrPacked
		}
		// The copy may run into the bytes it is producing, so copy one byte at a time.
		for i := 0; i < k; i++ {
			out = append(out, out[len(out)-dist])
		}
	}
	if len(out) != size {
		return nil, ErrPacked
	}
	return parseRow(out, depth, b)
}

// render prints each field: type:length:first eight bytes in hex for a scalar, type:[fields] for
// a group.
func render(fields []Field) string {
	parts := make([]string, len(fields))
	for i, f := range fields {
		if f.Kind == 8 || f.Kind == 9 {
			parts[i] = fmt.Sprintf("%d:[%s]", f.Kind, render(f.Inner))
		} else {
			parts[i] = fmt.Sprintf("%d:%d:%x", f.Kind, len(f.Value), f.Value[:min(len(f.Value), 8)])
		}
	}
	return strings.Join(parts, " ")
}

func reply(line string) string {
	buf, err := hex.DecodeString(line)
	if err != nil {
		return "err hex"
	}
	fields, err := parseRow(buf, 0, &budget{})
	if err != nil {
		return "err " + err.Error()
	}
	if len(fields) == 0 {
		return "ok"
	}
	return "ok " + render(fields)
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
