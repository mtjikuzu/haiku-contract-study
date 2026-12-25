package main

// maxUnpacked is the most bytes all the packed groups of one message may unpack to, in total.
const maxUnpacked = 65536

// readVarint reads a base-128 number at index at of b: 7 bits per byte, lowest first, the top
// bit set on every byte but the last, at most 4 bytes. It returns the number and the index
// after it.
func readVarint(b []byte, at int) (int, int, bool) {
	val := 0
	for i := 0; i < 4 && at+i < len(b); i++ {
		c := b[at+i]
		val |= int(c&127) << (7 * i)
		if c < 128 {
			return val, at + i + 1, true
		}
	}
	return 0, 0, false
}

// unpack expands the value of a packed group: the stated size, then blocks until the value
// ends. The result is the unpacked bytes.
func unpack(value []byte, st *state) ([]byte, error) {
	size, at, ok := readVarint(value, 0)
	if !ok {
		return nil, ErrPacked
	}
	// The budget counts the stated size, even if the blocks turn out to be bad.
	if size > maxUnpacked-st.packed {
		return nil, ErrTooBig
	}
	st.packed += size

	out := make([]byte, 0, size)
	for at < len(value) {
		b := value[at]
		if b < 128 {
			// A plain block: copied as it is.
			n := int(b) + 1
			at++
			if n > len(value)-at || n > size-len(out) {
				return nil, ErrPacked
			}
			out = append(out, value[at:at+n]...)
			at += n
			continue
		}
		// A repeat block: copies bytes from dist back. The copy may overlap what it produces.
		n := int(b&127) + 3
		dist, next, ok := readVarint(value, at+1)
		if !ok || dist < 1 || dist > len(out) || n > size-len(out) {
			return nil, ErrPacked
		}
		for i := 0; i < n; i++ {
			out = append(out, out[len(out)-dist])
		}
		at = next
	}
	if len(out) != size {
		return nil, ErrPacked
	}
	return out, nil
}
