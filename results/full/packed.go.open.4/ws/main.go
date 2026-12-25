// The parser's command loop: one hex message per stdin line, one reply per stdout line.
package main

import (
	"encoding/hex"
	"fmt"
	"io"
	"os"
	"strings"
)

// Field is one field of a row. Types 8 and 9 are groups and keep their contents in Fields;
// every other type keeps its bytes in Value.
type Field struct {
	Kind   byte
	Value  []byte
	Fields []Field
}

// parse reads a message: a row of fields. The message as a whole may unpack packed groups to at
// most MaxUnpacked bytes.
func parse(buf []byte) ([]Field, error) {
	left := MaxUnpacked
	return parseRow(buf, 0, &left)
}

// parseRow reads one row of fields from buf. open is how many groups enclose the row; left is
// how many unpacked bytes the message may still take.
//
// A field is one type byte, a length, then the value. The checksum (type 10) covers every byte
// of the row before it, so each row keeps its own running sum.
func parseRow(buf []byte, open int, left *int) ([]Field, error) {
	var out []Field
	at := 0
	var sum uint32
	summed := 0 // buf[:summed] is already in sum
	for at < len(buf) {
		start := at
		kind := buf[at]
		if kind == 0 || kind > 10 {
			return nil, ErrBadType
		}
		if (kind == 8 || kind == 9) && open+1 > MaxDepth {
			return nil, ErrBadType
		}
		n, next, err := readLength(buf, start+1)
		if err != nil {
			return nil, err
		}
		if n > MaxValue(kind) {
			return nil, ErrTooLong
		}
		if n > len(buf)-next {
			return nil, ErrTruncated
		}
		length, err := NewFieldLen(n)
		if err != nil {
			return nil, err
		}
		value := ReadBytes(buf, next, length)
		at = next + n

		switch kind {
		case 8:
			inner, err := parseRow(value, open+1, left)
			if err != nil {
				return nil, err
			}
			out = append(out, Field{Kind: kind, Fields: inner})
		case 9:
			row, err := unpack(value, left)
			if err != nil {
				return nil, err
			}
			inner, err := parseRow(row, open+1, left)
			if err != nil {
				return nil, err
			}
			out = append(out, Field{Kind: kind, Fields: inner})
		case 10:
			if n != 4 {
				return nil, ErrChecksum
			}
			for ; summed < start; summed++ {
				sum += uint32(buf[summed])
			}
			if sum != uint32(value[0])<<24|uint32(value[1])<<16|uint32(value[2])<<8|uint32(value[3]) {
				return nil, ErrChecksum
			}
			out = append(out, Field{Kind: kind, Value: value})
		default:
			out = append(out, Field{Kind: kind, Value: value})
		}
	}
	return out, nil
}

// readLength reads a length at buf[at]. A byte below 128 is the length. A byte of 128 or more
// says how many big-endian bytes of length follow, 1 to 4 of them.
func readLength(buf []byte, at int) (int, int, error) {
	if at >= len(buf) {
		return 0, 0, ErrTruncated
	}
	b := buf[at]
	if b < 128 {
		return int(b), at + 1, nil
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
	// Anything over MaxRead is too long for every type; cap it so it fits an int.
	n = min(n, uint64(MaxRead)+1)
	return int(n), at + 1 + count, nil
}

// readBase128 reads a base-128 number at b[at]: 7 bits per byte, lowest first, the top bit set
// on every byte but the last, at most 4 bytes. It returns the number and the index after it.
func readBase128(b []byte, at int) (int, int, error) {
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

// unpack expands a packed group's value into the row it stands for. The value starts with the
// unpacked size, then blocks. A byte below 128 starts a plain block that copies that byte plus 1
// bytes. A byte of 128 or more starts a repeat of its low 7 bits plus 3 bytes, from a distance
// given as a base-128 number, where 1 is the last unpacked byte. The size counts against left
// before anything is unpacked.
func unpack(body []byte, left *int) ([]byte, error) {
	size, at, err := readBase128(body, 0)
	if err != nil {
		return nil, err
	}
	if size > *left {
		return nil, ErrTooBig
	}
	*left -= size

	out := make([]byte, 0, size)
	for at < len(body) {
		b := body[at]
		at++
		if b < 128 {
			n := int(b) + 1
			if n > len(body)-at || n > size-len(out) {
				return nil, ErrPacked
			}
			out = append(out, body[at:at+n]...)
			at += n
			continue
		}
		n := int(b&0x7f) + 3
		dist, next, err := readBase128(body, at)
		if err != nil {
			return nil, err
		}
		at = next
		if dist < 1 || dist > len(out) || n > size-len(out) {
			return nil, ErrPacked
		}
		// Copy one byte at a time: the source may run into the bytes being produced.
		for i := 0; i < n; i++ {
			out = append(out, out[len(out)-dist])
		}
	}
	if len(out) != size {
		return nil, ErrPacked
	}
	return out, nil
}

// show prints fields separated by single spaces. A leaf is type:length:first eight bytes in hex;
// a group is type:[contents].
func show(fields []Field) string {
	parts := make([]string, len(fields))
	for i, f := range fields {
		if f.Kind == 8 || f.Kind == 9 {
			parts[i] = fmt.Sprintf("%d:[%s]", f.Kind, show(f.Fields))
		} else {
			parts[i] = fmt.Sprintf("%d:%d:%x", f.Kind, len(f.Value), f.Value[:min(len(f.Value), 8)])
		}
	}
	return strings.Join(parts, " ")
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
	if len(fields) == 0 {
		return "ok"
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
