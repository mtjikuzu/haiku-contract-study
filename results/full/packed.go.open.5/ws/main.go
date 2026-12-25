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

// Field types.
const (
	kindFirmware  = 7
	kindGroup     = 8  // value is a row of fields
	kindPacked    = 9  // value is a packed row of fields
	kindChecksum  = 10 // 4-byte sum of the bytes before it in its row
	maxKind       = 10
	maxGroupDepth = 4 // groups of either kind may nest this deep, no deeper
)

type Field struct {
	Kind  byte
	Value []byte  // plain fields
	Inner []Field // groups and packed groups
}

// state is shared by all rows of one message.
type state struct {
	budget int // bytes the packed groups of this message may still unpack to
}

// readLength reads the length that starts at buf[at]. It returns the length and the index after it.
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

// readBase128 reads a base-128 number of at most 4 bytes, lowest 7 bits first, from b[at].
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

// unpack expands the value of a packed group into its unpacked bytes.
func unpack(value []byte, st *state) ([]byte, error) {
	size, at, err := readBase128(value, 0)
	if err != nil {
		return nil, err
	}
	// The stated size counts even if the blocks are bad, and is checked before anything is made.
	if size > st.budget {
		return nil, ErrTooBig
	}
	st.budget -= size
	out := make([]byte, 0, size)
	for at < len(value) {
		h := value[at]
		at++
		if h < 128 {
			n := int(h) + 1
			if n > len(value)-at || n > size-len(out) {
				return nil, ErrPacked
			}
			length, err := NewFieldLen(n)
			if err != nil {
				return nil, ErrPacked
			}
			out = append(out, ReadBytes(value, at, length)...)
			at += n
			continue
		}
		count := int(h&0x7f) + 3
		dist, next, err := readBase128(value, at)
		if err != nil || dist == 0 || dist > len(out) || count > size-len(out) {
			return nil, ErrPacked
		}
		at = next
		for i := 0; i < count; i++ { // byte by byte, so the copy may overlap what it makes
			out = append(out, out[len(out)-dist])
		}
	}
	if len(out) != size {
		return nil, ErrPacked
	}
	return out, nil
}

// parseRow reads a row of fields. depth is the number of groups it sits inside.
func parseRow(buf []byte, depth int, st *state) ([]Field, error) {
	var out []Field
	var sum uint32 // sum of buf[0:start], the bytes before the field being read
	at := 0
	for at < len(buf) {
		start := at
		kind := buf[at]
		if kind == 0 || kind > maxKind {
			return nil, ErrBadType
		}
		if len(buf)-at < 2 {
			return nil, ErrTruncated
		}
		n, next, err := readLength(buf, at+1)
		if err != nil {
			return nil, err
		}
		limit := MaxField
		if kind == kindFirmware {
			limit = MaxFirmware
		}
		if n > limit {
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
		end := next + n

		switch kind {
		case kindGroup, kindPacked:
			if depth+1 > maxGroupDepth {
				return nil, ErrBadType
			}
			row := value
			if kind == kindPacked {
				if row, err = unpack(value, st); err != nil {
					return nil, err
				}
			}
			inner, err := parseRow(row, depth+1, st)
			if err != nil {
				return nil, err
			}
			out = append(out, Field{Kind: kind, Inner: inner})
		case kindChecksum:
			if n != 4 || binary.BigEndian.Uint32(value) != sum {
				return nil, ErrChecksum
			}
			out = append(out, Field{Kind: kind, Value: value})
		default:
			out = append(out, Field{Kind: kind, Value: value})
		}

		for _, c := range buf[start:end] {
			sum += uint32(c)
		}
		at = end
	}
	return out, nil
}

// text prints one field: type:length:first eight bytes in hex, or type:[inner fields] for groups.
func text(f Field) string {
	if f.Kind == kindGroup || f.Kind == kindPacked {
		parts := make([]string, len(f.Inner))
		for i, in := range f.Inner {
			parts[i] = text(in)
		}
		return fmt.Sprintf("%d:[%s]", f.Kind, strings.Join(parts, " "))
	}
	return fmt.Sprintf("%d:%d:%x", f.Kind, len(f.Value), f.Value[:min(len(f.Value), 8)])
}

// show prints the fields of a message.
func show(fields []Field) string {
	var b strings.Builder
	b.WriteString("ok")
	for _, f := range fields {
		b.WriteString(" ")
		b.WriteString(text(f))
	}
	return b.String()
}

func reply(line string) string {
	b, err := hex.DecodeString(line)
	if err != nil {
		return "err hex"
	}
	st := &state{budget: MaxUnpacked}
	fields, err := parseRow(b, 0, st)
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
