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
	ErrChecksum = errors.New("checksum")
	ErrTooBig   = errors.New("toobig")
)

const (
	maxFirmware   = 4096  // type 7
	maxOther      = 1024  // every other type
	maxGroupDepth = 4     // groups may nest this deep
	maxUnpacked   = 65536 // all packed groups in one message together
	headBytes     = 8     // bytes of a value shown in a reply
)

type Field struct {
	Kind   byte
	Length int
	Head   []byte  // first eight bytes of the value
	Inner  []Field // the row inside a group (types 8 and 9)
}

// message holds the state that spans one whole message.
type message struct {
	unpacked int // sum of the sizes stated by all packed groups so far
}

// parse reads a message: a row of fields.
func parse(buf []byte) ([]Field, error) {
	m := &message{}
	return m.row(buf, 0)
}

// row reads a row of fields that fills buf. depth is how many groups enclose the row.
func (m *message) row(buf []byte, depth int) ([]Field, error) {
	var out []Field
	var sum uint32 // sum of every byte of the row before the current field
	at := 0
	for at < len(buf) {
		kind := buf[at]
		if kind == 0 || kind > 10 {
			return nil, ErrBadType
		}
		if (kind == 8 || kind == 9) && depth+1 > maxGroupDepth {
			return nil, ErrBadType
		}
		n, start, err := fieldLen(buf, at, kind)
		if err != nil {
			return nil, err
		}
		value, err := readValue(buf, start, n)
		if err != nil {
			return nil, err
		}
		f := Field{Kind: kind, Length: n, Head: value[:min(len(value), headBytes)]}
		switch kind {
		case 8:
			f.Inner, err = m.row(value, depth+1)
		case 9:
			var unpacked []byte
			unpacked, err = m.unpack(value)
			if err == nil {
				f.Inner, err = m.row(unpacked, depth+1)
			}
		case 10:
			if n != 4 || binary.BigEndian.Uint32(value) != sum {
				err = ErrChecksum
			}
		}
		if err != nil {
			return nil, err
		}
		out = append(out, f)
		end := start + n
		for _, c := range buf[at:end] {
			sum += uint32(c)
		}
		at = end
	}
	return out, nil
}

// fieldLen reads the length of the field whose type byte is at buf[at]. It returns the length
// and the index where the value starts, and checks that the value lies inside buf.
func fieldLen(buf []byte, at int, kind byte) (int, int, error) {
	if at+1 >= len(buf) {
		return 0, 0, ErrTruncated
	}
	start := at + 2
	var n uint64
	if b := buf[at+1]; b < 128 {
		n = uint64(b)
	} else {
		k := int(b & 0x7f)
		if k < 1 || k > 4 {
			return 0, 0, ErrTooLong
		}
		if k > len(buf)-start {
			return 0, 0, ErrTruncated
		}
		for _, c := range buf[start : start+k] {
			n = n<<8 | uint64(c)
		}
		start += k
	}
	limit := uint64(maxOther)
	if kind == 7 {
		limit = maxFirmware
	}
	if n > limit {
		return 0, 0, ErrTooLong
	}
	if n > uint64(len(buf)-start) {
		return 0, 0, ErrTruncated
	}
	return int(n), start, nil
}

// readValue copies n bytes of buf from at. Each read takes at most MaxRead bytes, so a value
// longer than that is read in pieces.
func readValue(buf []byte, at, n int) ([]byte, error) {
	var out []byte
	for n > 0 {
		chunk := min(n, MaxRead)
		length, err := NewFieldLen(chunk)
		if err != nil {
			return nil, err
		}
		out = append(out, ReadBytes(buf, at, length)...)
		at += chunk
		n -= chunk
	}
	return out, nil
}

// unpack expands a packed value: the unpacked size, then blocks until the value ends.
func (m *message) unpack(pk []byte) ([]byte, error) {
	size, at, err := varint(pk, 0)
	if err != nil {
		return nil, err
	}
	// The limit counts the size each group states, before any block is looked at.
	m.unpacked += size
	if m.unpacked > maxUnpacked {
		return nil, ErrTooBig
	}
	out := make([]byte, 0, size)
	for at < len(pk) {
		b := pk[at]
		if b < 128 {
			// Plain block: the byte plus 1 bytes, copied as they are.
			n := int(b) + 1
			at++
			if n > len(pk)-at {
				return nil, ErrPacked
			}
			part, err := readValue(pk, at, n)
			if err != nil {
				return nil, err
			}
			out = append(out, part...)
			at += n
		} else {
			// Repeat block: low 7 bits plus 3 bytes, copied from dist bytes back. The copy may
			// run into the bytes it is producing.
			count := int(b&0x7f) + 3
			dist, next, err := varint(pk, at+1)
			if err != nil {
				return nil, err
			}
			at = next
			if dist < 1 || dist > len(out) {
				return nil, ErrPacked
			}
			for range count {
				out = append(out, out[len(out)-dist])
			}
		}
		if len(out) > size {
			return nil, ErrPacked
		}
	}
	if len(out) != size {
		return nil, ErrPacked
	}
	return out, nil
}

// varint reads a base-128 number from buf at at: 7 bits per byte, lowest first, the top bit set
// on every byte but the last. It takes at most four bytes. It returns the number and the index
// after it.
func varint(buf []byte, at int) (int, int, error) {
	n := 0
	for i := range 4 {
		if at >= len(buf) {
			return 0, 0, ErrPacked
		}
		b := buf[at]
		at++
		n |= int(b&0x7f) << (7 * i)
		if b < 128 {
			return n, at, nil
		}
	}
	return 0, 0, ErrPacked
}

// show prints a row: each field, separated by single spaces.
func show(fields []Field) string {
	parts := make([]string, len(fields))
	for i, f := range fields {
		parts[i] = f.String()
	}
	return strings.Join(parts, " ")
}

// String prints a group as type:[fields] and any other field as type:length:first eight bytes.
func (f Field) String() string {
	if f.Kind == 8 || f.Kind == 9 {
		return fmt.Sprintf("%d:[%s]", f.Kind, show(f.Inner))
	}
	return fmt.Sprintf("%d:%d:%x", f.Kind, f.Length, f.Head)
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
