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

// MaxRead is the most bytes one read may take from a message. It is the largest value any field
// may have (firmware fields, type 7).
const MaxRead = 4096

// Value limits per field type. A longer value is ErrTooLong.
const (
	MaxField    = 1024 // every type except firmware
	MaxFirmware = 4096 // type 7
)

// MaxUnpacked is the most bytes all packed groups (type 9) in one message may unpack to together.
const MaxUnpacked = 65536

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
