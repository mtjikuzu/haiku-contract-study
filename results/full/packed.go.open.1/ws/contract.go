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

// MaxRead is the most bytes one read may take from a message: the firmware field (type 7) limit.
const MaxRead = 4096

// MaxField is the most bytes a field of any other type may hold.
const MaxField = 1024

// MaxUnpacked is the most bytes all packed groups in one message may unpack to, in total.
const MaxUnpacked = 65536

// fieldLimit is the longest value a field of the given type may have.
func fieldLimit(kind byte) int {
	if kind == 7 {
		return MaxRead
	}
	return MaxField
}

// FieldLen is the length of one read: never more than fieldLimit for its type. Make one with
// NewFieldLen.
type FieldLen struct{ n int }

func NewFieldLen(n int, kind byte) (FieldLen, error) {
	if n < 0 || n > fieldLimit(kind) {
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
