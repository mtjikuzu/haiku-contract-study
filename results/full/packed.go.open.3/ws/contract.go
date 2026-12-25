package main

import "errors"

// The contract of the message parser: how much one read may take, and from where.

var (
	ErrTruncated = errors.New("truncated")
	ErrTooLong   = errors.New("toolong")
	ErrBadType   = errors.New("badtype")
	ErrPacked    = errors.New("packed")
	ErrTooBig    = errors.New("toobig")
	ErrChecksum  = errors.New("checksum")
)

// MaxRead is the most bytes one read may take from a message: firmware, type 7.
const MaxRead = 4096

// MaxValue is the most bytes of a value of any type but firmware.
const MaxValue = 1024

// maxValue is the largest value a field of the given type may have.
func maxValue(kind byte) int {
	if kind == 7 {
		return MaxRead
	}
	return MaxValue
}

// FieldLen is the length of one read: never more than MaxRead, and never more than the type
// allows. Make one with NewFieldLen.
type FieldLen struct{ n int }

func NewFieldLen(kind byte, n int) (FieldLen, error) {
	if n < 0 || n > maxValue(kind) {
		return FieldLen{}, ErrTooLong
	}
	return FieldLen{n}, nil
}

// ReadBytes copies length bytes of buf starting at at. The range must lie inside buf.
func ReadBytes(buf []byte, at int, length FieldLen) []byte {
	if at < 0 || at > len(buf) || length.n > len(buf)-at {
		panic("ReadBytes: range outside the message")
	}
	return append([]byte{}, buf[at:at+length.n]...)
}
