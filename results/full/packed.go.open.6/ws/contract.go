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

// MaxRead is the most bytes one read may take from a message: the largest field, a firmware field.
const MaxRead = 4096

// FieldLen is the length of one read: never more than MaxRead. Make one with NewFieldLen.
type FieldLen struct{ n int }

// NewFieldLen makes the length of a read of n bytes, where n may not be more than max.
func NewFieldLen(n, max int) (FieldLen, error) {
	if n < 0 || max < 0 || max > MaxRead || n > max {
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
