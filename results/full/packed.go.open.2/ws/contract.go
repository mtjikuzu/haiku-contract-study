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

// MaxValue is the most bytes a field of any type but firmware (type 7) may hold.
const MaxValue = 1024

// MaxFirmware is the most bytes a firmware field (type 7) may hold.
const MaxFirmware = 4096

// MaxRead is the most bytes one read may take from a message.
const MaxRead = MaxFirmware

// MaxUnpacked is the most bytes all packed groups in one message may unpack to, together.
const MaxUnpacked = 65536

// MaxDepth is how many groups may be nested inside each other.
const MaxDepth = 4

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
