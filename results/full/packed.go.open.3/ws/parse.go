package main

import "encoding/binary"

const (
	typeGroup    = 8
	typePacked   = 9
	typeChecksum = 10
	maxType      = 10
	maxDepth     = 4 // groups may sit inside each other this many levels deep
)

type Field struct {
	Kind  byte
	Value []byte  // the raw value
	Inner []Field // the fields of a group, or of a packed group's unpacked bytes
}

// state is shared by all the rows of one message.
type state struct {
	packed int // the sizes the packed groups state, added up
}

// parse reads a message: a row of fields at depth 0.
func parse(buf []byte) ([]Field, error) {
	return parseRow(buf, 0, &state{})
}

// parseRow reads one row of fields. depth is how many groups enclose the row.
func parseRow(buf []byte, depth int, st *state) ([]Field, error) {
	var out []Field
	at := 0
	var sum uint64 // the sum of buf[:summed]
	summed := 0
	for at < len(buf) {
		kind := buf[at]
		if kind == 0 || kind > maxType {
			return nil, ErrBadType
		}
		if (kind == typeGroup || kind == typePacked) && depth+1 > maxDepth {
			return nil, ErrBadType
		}
		n, next, err := readLength(buf, at+1, kind)
		if err != nil {
			return nil, err
		}
		length, err := NewFieldLen(kind, n)
		if err != nil {
			return nil, err
		}
		if kind == typeChecksum {
			if n != 4 {
				return nil, ErrChecksum
			}
			for ; summed < at; summed++ {
				sum += uint64(buf[summed])
			}
			if sum != uint64(binary.BigEndian.Uint32(buf[next:next+4])) {
				return nil, ErrChecksum
			}
		}
		f := Field{Kind: kind, Value: ReadBytes(buf, next, length)}
		switch kind {
		case typeGroup:
			f.Inner, err = parseRow(f.Value, depth+1, st)
		case typePacked:
			var row []byte
			row, err = unpack(f.Value, st)
			if err == nil {
				f.Inner, err = parseRow(row, depth+1, st)
			}
		}
		if err != nil {
			return nil, err
		}
		out = append(out, f)
		at = next + n
	}
	return out, nil
}

// readLength reads the length of a field of the given type. at is the index of the length
// byte. It returns the length and the index where the value starts.
func readLength(buf []byte, at int, kind byte) (int, int, error) {
	if at >= len(buf) {
		return 0, 0, ErrTruncated
	}
	b := buf[at]
	n, next := int(b), at+1
	if b >= 128 {
		k := int(b & 127)
		if k < 1 || k > 4 {
			return 0, 0, ErrTooLong
		}
		if len(buf)-(at+1) < k {
			return 0, 0, ErrTruncated
		}
		n = 0
		for _, c := range buf[at+1 : at+1+k] {
			n = n<<8 | int(c)
		}
		next = at + 1 + k
	}
	if _, err := NewFieldLen(kind, n); err != nil {
		return 0, 0, err
	}
	if n > len(buf)-next {
		return 0, 0, ErrTruncated
	}
	return n, next, nil
}
