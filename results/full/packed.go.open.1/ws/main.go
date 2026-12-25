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

// Field types with a meaning beyond a plain value.
const (
	typeFirmware = 7
	typeGroup    = 8
	typePacked   = 9
	typeChecksum = 10
	maxKind      = 10
	maxDepth     = 4 // groups may nest this deep; one more is err badtype
)

type Field struct {
	Kind  byte
	Value []byte  // every type but 8, 9
	Kids  []Field // types 8 and 9: the fields of the group
}

// msgState is the bookkeeping for one message.
type msgState struct {
	unpacked int // sum of the sizes stated by all packed groups so far
}

// parse reads a message: a row of fields at the top level.
func parse(buf []byte) ([]Field, error) {
	var st msgState
	return parseRow(buf, 0, &st)
}

// parseRow reads one row of fields. depth is how many groups enclose this row.
func parseRow(buf []byte, depth int, st *msgState) ([]Field, error) {
	var out []Field
	var sum uint32 // sum of all bytes of the fields before the current one in this row
	at := 0
	for at < len(buf) {
		start := at
		kind := buf[at]
		if kind == 0 || kind > maxKind {
			return nil, ErrBadType
		}
		if (kind == typeGroup || kind == typePacked) && depth >= maxDepth {
			return nil, ErrBadType
		}
		n, valueAt, err := readLength(buf, at+1, kind)
		if err != nil {
			return nil, err
		}
		if kind == typeChecksum && n != 4 {
			return nil, ErrChecksum
		}
		if n > len(buf)-valueAt {
			return nil, ErrTruncated
		}
		end := valueAt + n
		f := Field{Kind: kind}
		switch kind {
		case typeGroup:
			f.Kids, err = parseRow(buf[valueAt:end], depth+1, st)
		case typePacked:
			f.Kids, err = parsePacked(buf[valueAt:end], depth+1, st)
		default:
			if kind == typeChecksum && binary.BigEndian.Uint32(buf[valueAt:end]) != sum {
				return nil, ErrChecksum
			}
			var length FieldLen
			length, err = NewFieldLen(n, kind)
			if err == nil {
				f.Value = ReadBytes(buf, valueAt, length)
			}
		}
		if err != nil {
			return nil, err
		}
		for _, b := range buf[start:end] {
			sum += uint32(b)
		}
		out = append(out, f)
		at = end
	}
	return out, nil
}

// readLength reads the length of the field whose type byte is just before at. A length byte
// below 128 is the length. A byte of 128 or more says how many bytes of length follow (1 to 4,
// most significant first). It returns the length and the offset of the value.
func readLength(buf []byte, at int, kind byte) (int, int, error) {
	if at >= len(buf) {
		return 0, 0, ErrTruncated
	}
	first := buf[at]
	at++
	if first < 128 {
		return int(first), at, nil
	}
	count := int(first & 0x7f)
	if count < 1 || count > 4 {
		return 0, 0, ErrTooLong
	}
	if len(buf)-at < count {
		return 0, 0, ErrTruncated
	}
	n := 0
	for _, b := range buf[at : at+count] {
		n = n<<8 | int(b)
	}
	at += count
	if _, err := NewFieldLen(n, kind); err != nil {
		return 0, 0, err
	}
	return n, at, nil
}

// readBase128 reads a number of at most 4 bytes, 7 bits each, lowest first, with the top bit set
// on every byte but the last. It returns the number and the offset after it.
func readBase128(b []byte, at int) (int, int, bool) {
	v := 0
	for i := 0; i < 4; i++ {
		if at >= len(b) {
			return 0, 0, false
		}
		c := b[at]
		at++
		v |= int(c&0x7f) << (7 * i)
		if c < 128 {
			return v, at, true
		}
	}
	return 0, 0, false
}

// parsePacked unpacks a packed group's value and reads the unpacked bytes as a row.
func parsePacked(value []byte, depth int, st *msgState) ([]Field, error) {
	size, at, ok := readBase128(value, 0)
	if !ok {
		return nil, ErrPacked
	}
	// The stated size counts even if the blocks turn out bad.
	st.unpacked += size
	if st.unpacked > MaxUnpacked {
		return nil, ErrTooBig
	}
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
		n := int(b&0x7f) + 3
		dist, next, ok := readBase128(value, at)
		if !ok || dist == 0 || dist > len(out) || n > size-len(out) {
			return nil, ErrPacked
		}
		at = next
		// Copy one byte at a time: the repeat may overlap the bytes it is producing.
		for i := 0; i < n; i++ {
			out = append(out, out[len(out)-dist])
		}
	}
	if len(out) != size {
		return nil, ErrPacked
	}
	return parseRow(out, depth, st)
}

// show prints the top-level fields: "ok", then each field.
func show(fields []Field) string {
	return "ok " + showRow(fields)
}

// showRow prints the fields of one row, separated by single spaces.
func showRow(fields []Field) string {
	parts := make([]string, len(fields))
	for i, f := range fields {
		parts[i] = showField(f)
	}
	return strings.Join(parts, " ")
}

// showField prints a group as type:[fields], and any other field as type:length:first eight bytes.
func showField(f Field) string {
	if f.Kind == typeGroup || f.Kind == typePacked {
		return fmt.Sprintf("%d:[%s]", f.Kind, showRow(f.Kids))
	}
	return fmt.Sprintf("%d:%d:%x", f.Kind, len(f.Value), f.Value[:min(len(f.Value), 8)])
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
