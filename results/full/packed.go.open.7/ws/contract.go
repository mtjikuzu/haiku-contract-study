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

// Most bytes a field value may hold. Type 7 (firmware) is larger than every other type.
const (
	MaxFirmware = 4096
	MaxField    = 1024
)

// MaxValue is the most bytes one field of this type may hold.
func MaxValue(kind byte) int {
	if kind == 7 {
		return MaxFirmware
	}
	return MaxField
}

// FieldLen is the length of one read: never more than MaxValue of its type. Make one with NewFieldLen.
type FieldLen struct{ n int }

func NewFieldLen(kind byte, n int) (FieldLen, error) {
	if n < 0 || n > MaxValue(kind) {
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
