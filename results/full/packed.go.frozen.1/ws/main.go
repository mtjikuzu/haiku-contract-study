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
	maxValue    = 1024  // the most bytes of any field's value, except firmware
	maxFirmware = 4096  // the most bytes of a type 7 value
	maxDepth    = 4     // groups may sit inside each other this deep
	maxUnpacked = 65536 // the most bytes all packed groups in one message may unpack to
)

// Field is one field. Types 8 and 9 are groups: their fields are in Inner. Other types keep
// their value in Value.
type Field struct {
	Kind  byte
	Value []byte
	Inner []Field
}

// parser holds what must be counted across a whole message.
type parser struct {
	stated int // sum of the unpacked sizes all packed groups state so far
}

func parse(buf []byte) ([]Field, error) {
	p := &parser{}
	return p.row(buf, 0)
}

// row reads a row of fields from buf. depth is how many groups enclose this row.
func (p *parser) row(buf []byte, depth int) ([]Field, error) {
	var out []Field
	var sum uint32 // sum of the bytes of earlier fields in this row, for checksums
	at := 0
	for at < len(buf) {
		start := at
		kind := buf[at]
		if kind == 0 || kind > 10 {
			return nil, ErrBadType
		}
		if (kind == 8 || kind == 9) && depth == maxDepth {
			return nil, ErrBadType
		}
		if len(buf)-at < 2 {
			return nil, ErrTruncated
		}
		n, hdr, err := fieldLength(buf, at+1)
		if err != nil {
			return nil, err
		}
		limit := uint64(maxValue)
		if kind == 7 {
			limit = maxFirmware
		}
		if n > limit {
			return nil, ErrTooLong
		}
		if uint64(len(buf)-hdr) < n {
			return nil, ErrTruncated
		}
		end := hdr + int(n)
		raw := fetch(buf, start, end-start)
		body := raw[hdr-start:]

		f := Field{Kind: kind}
		switch kind {
		case 8:
			f.Inner, err = p.row(body, depth+1)
		case 9:
			var unpacked []byte
			unpacked, err = p.unpack(body)
			if err == nil {
				f.Inner, err = p.row(unpacked, depth+1)
			}
		case 10:
			if n != 4 || binary.BigEndian.Uint32(body) != sum {
				err = ErrChecksum
			}
			f.Value = body
		default:
			f.Value = body
		}
		if err != nil {
			return nil, err
		}
		out = append(out, f)
		for _, c := range raw {
			sum += uint32(c)
		}
		at = end
	}
	return out, nil
}

// fieldLength reads the length at buf[at:]. A byte below 128 is the length. A byte of 128 or
// more gives the count (1 to 4) of big-endian length bytes that follow it. It returns the
// length and the offset just past it.
func fieldLength(buf []byte, at int) (uint64, int, error) {
	lb := buf[at]
	if lb < 128 {
		return uint64(lb), at + 1, nil
	}
	k := int(lb & 0x7f)
	if k < 1 || k > 4 {
		return 0, 0, ErrTooLong
	}
	if len(buf)-(at+1) < k {
		return 0, 0, ErrTruncated
	}
	var n uint64
	for _, c := range buf[at+1 : at+1+k] {
		n = n<<8 | uint64(c)
	}
	return n, at + 1 + k, nil
}

// unpack decodes the value of a packed group and returns the unpacked bytes.
func (p *parser) unpack(value []byte) ([]byte, error) {
	size, at, err := base128(value, 0)
	if err != nil {
		return nil, err
	}
	p.stated += size
	if p.stated > maxUnpacked {
		return nil, ErrTooBig
	}
	out := make([]byte, 0, size)
	for at < len(value) {
		b := value[at]
		at++
		if b < 128 {
			cnt := int(b) + 1
			if cnt > len(value)-at || cnt > size-len(out) {
				return nil, ErrPacked
			}
			out = append(out, value[at:at+cnt]...)
			at += cnt
			continue
		}
		cnt := int(b&0x7f) + 3
		dist, next, err := base128(value, at)
		if err != nil {
			return nil, err
		}
		at = next
		if dist < 1 || dist > len(out) || cnt > size-len(out) {
			return nil, ErrPacked
		}
		for i := 0; i < cnt; i++ { // byte by byte, so a repeat may copy bytes it is making
			out = append(out, out[len(out)-dist])
		}
	}
	if len(out) != size {
		return nil, ErrPacked
	}
	return out, nil
}

// base128 reads a number of at most 4 bytes, 7 bits each, lowest first, with the top bit set on
// every byte but the last. It returns the number and the offset just past it.
func base128(b []byte, at int) (int, int, error) {
	val := 0
	for i := 0; i < 4; i++ {
		if at+i >= len(b) {
			return 0, 0, ErrPacked
		}
		c := b[at+i]
		val |= int(c&0x7f) << (7 * i)
		if c < 128 {
			return val, at + i + 1, nil
		}
	}
	return 0, 0, ErrPacked
}

// fetch copies n bytes of buf from at. The range must lie inside buf. It reads in pieces of at
// most MaxRead, as the contract requires.
func fetch(buf []byte, at, n int) []byte {
	out := make([]byte, 0, n)
	for n > 0 {
		k := min(n, MaxRead)
		piece, err := NewFieldLen(k)
		if err != nil {
			panic(err) // cannot happen: k is at most MaxRead
		}
		out = append(out, ReadBytes(buf, at, piece)...)
		at += k
		n -= k
	}
	return out
}

// text prints a field: type:length:first eight bytes in hex, or type:[inner fields] for a group.
func text(f Field) string {
	if f.Kind == 8 || f.Kind == 9 {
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
	out := "ok"
	for _, f := range fields {
		out += " " + text(f)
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
