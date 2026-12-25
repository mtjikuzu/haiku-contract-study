package main

import "errors"

// The contract of the message parser: how much one read may take, and from where.

var (
	ErrTruncated = errors.New("truncated")
	ErrTooLong   = errors.New("toolong")
	ErrBadType   = errors.New("badtype")
)

// MaxRead is the most bytes one read may take from a message.
const MaxRead = 1024

// FieldLen is the length of one read: never more than MaxRead. Make one with NewFieldLen.
type FieldLen struct{ n int }

func NewFieldLen(n int) (FieldLen, error) {
	if n < 0 || n > MaxRead {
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
