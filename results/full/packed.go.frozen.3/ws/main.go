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
	typeFirmware = 7
	typeGroup    = 8
	typePacked   = 9
	typeChecksum = 10
	maxType      = 10

	maxValue    = 1024  // longest value of any type but firmware
	maxFirmware = 4096  // longest value of type 7
	maxUnpacked = 65536 // unpacked bytes of all packed groups in one message together
	maxDepth    = 4     // deepest nesting of groups and packed groups
)

// parser holds what must be counted across one whole message.
type parser struct {
	unpacked int // unpacked bytes stated by all packed groups so far
}

// readN copies n bytes of buf at at, through the contract's FieldLen so no read is over MaxRead.
func readN(buf []byte, at, n int) ([]byte, error) {
	length, err := NewFieldLen(n)
	if err != nil {
		return nil, err
	}
	return ReadBytes(buf, at, length), nil
}

// fieldLength reads the length of the field whose type byte is at buf[at], and returns the length
// and where the value starts.
func fieldLength(buf []byte, at int, kind byte) (int, int, error) {
	first := buf[at+1]
	if first < 128 {
		if int(first) > len(buf)-(at+2) {
			return 0, 0, ErrTruncated
		}
		return checkLength(kind, int(first), at+2)
	}
	count := int(first & 0x7f)
	if count < 1 || count > 4 {
		return 0, 0, ErrTooLong
	}
	if count > len(buf)-(at+2) {
		return 0, 0, ErrTruncated
	}
	n := 0
	for i := 0; i < count; i++ {
		n = n<<8 | int(buf[at+2+i])
	}
	start := at + 2 + count
	if n > len(buf)-start {
		// Check the limit first so an oversized length reports toolong, not truncated.
		if _, _, err := checkLength(kind, n, start); err != nil {
			return 0, 0, err
		}
		return 0, 0, ErrTruncated
	}
	return checkLength(kind, n, start)
}

// checkLength applies the per-type limit and the bounds of the row.
func checkLength(kind byte, n, start int) (int, int, error) {
	limit := maxValue
	if kind == typeFirmware {
		limit = maxFirmware
	}
	if n > limit {
		return 0, 0, ErrTooLong
	}
	return n, start, nil
}

// base128 reads a number of at most 4 bytes, lowest 7 bits first; the top bit is set on every byte
// but the last. It returns the number and the index after it.
func base128(buf []byte, at int) (int, int, error) {
	v := 0
	for i := 0; i < 4; i++ {
		if at+i >= len(buf) {
			return 0, 0, ErrPacked
		}
		b := buf[at+i]
		v |= int(b&0x7f) << (7 * i)
		if b < 128 {
			return v, at + i + 1, nil
		}
	}
	return 0, 0, ErrPacked
}

// unpack expands the value of a packed group into the row it stands for.
func (p *parser) unpack(value []byte) ([]byte, error) {
	size, at, err := base128(value, 0)
	if err != nil {
		return nil, err
	}
	// The budget counts the size stated, even when the blocks turn out to be bad.
	if size > maxUnpacked-p.unpacked {
		return nil, ErrTooBig
	}
	p.unpacked += size

	out := make([]byte, 0, size)
	for at < len(value) {
		b := value[at]
		if b < 128 {
			n := int(b) + 1
			if n > len(value)-(at+1) || len(out)+n > size {
				return nil, ErrPacked
			}
			chunk, err := readN(value, at+1, n)
			if err != nil {
				return nil, err
			}
			out = append(out, chunk...)
			at += 1 + n
			continue
		}
		count := int(b&0x7f) + 3
		dist, next, err := base128(value, at+1)
		if err != nil {
			return nil, err
		}
		if dist < 1 || dist > len(out) || len(out)+count > size {
			return nil, ErrPacked
		}
		// Byte by byte, so a repeat may run into the bytes it is producing.
		for i := 0; i < count; i++ {
			out = append(out, out[len(out)-dist])
		}
		at = next
	}
	if len(out) != size {
		return nil, ErrPacked
	}
	return out, nil
}

// rowSum is the sum of the first end bytes of buf, modulo 2^32.
func rowSum(buf []byte, end int) (uint32, error) {
	var sum uint32
	for at := 0; at < end; {
		n := min(MaxRead, end-at)
		chunk, err := readN(buf, at, n)
		if err != nil {
			return 0, err
		}
		for _, b := range chunk {
			sum += uint32(b)
		}
		at += n
	}
	return sum, nil
}

// row parses one row of fields and returns each field printed. depth is how many groups enclose buf.
func (p *parser) row(buf []byte, depth int) ([]string, error) {
	var out []string
	at := 0
	for at < len(buf) {
		start := at
		kind := buf[at]
		if kind == 0 || kind > maxType {
			return nil, ErrBadType
		}
		if len(buf)-at < 2 {
			return nil, ErrTruncated
		}
		n, vat, err := fieldLength(buf, at, kind)
		if err != nil {
			return nil, err
		}
		value := buf[vat : vat+n]
		at = vat + n

		head, err := readN(value, 0, min(n, 8))
		if err != nil {
			return nil, err
		}
		var piece string
		switch kind {
		case typeGroup, typePacked:
			if depth+1 > maxDepth {
				return nil, ErrBadType
			}
			body := value
			if kind == typePacked {
				if body, err = p.unpack(value); err != nil {
					return nil, err
				}
			}
			inner, err := p.row(body, depth+1)
			if err != nil {
				return nil, err
			}
			piece = fmt.Sprintf("%d:[%s]", kind, strings.Join(inner, " "))
		case typeChecksum:
			if n != 4 {
				return nil, ErrChecksum
			}
			sum, err := rowSum(buf, start)
			if err != nil {
				return nil, err
			}
			if binary.BigEndian.Uint32(value) != sum {
				return nil, ErrChecksum
			}
			piece = fmt.Sprintf("%d:%d:%x", kind, n, head)
		default:
			piece = fmt.Sprintf("%d:%d:%x", kind, n, head)
		}
		out = append(out, piece)
	}
	return out, nil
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
		out += " " + f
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
