package main

import (
	"errors"
	"os"
)

// The contract of the document store: what a document name is, and how one is read.

var (
	ErrMissing = errors.New("missing")
	ErrRefused = errors.New("refused")
	ErrIO      = errors.New("io")
)

// IsPlainName reports whether s is letters, digits, '.', '_' and '-' only, 1 to 64 bytes,
// and does not start with a dot.
func IsPlainName(s string) bool {
	if s == "" || len(s) > 64 || s[0] == '.' {
		return false
	}
	for i := 0; i < len(s); i++ {
		c := s[i]
		ok := (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9') || c == '.' || c == '_' || c == '-'
		if !ok {
			return false
		}
	}
	return true
}

// DocName is the name of one entry directly inside a folder. Make one with NewDocName.
type DocName struct{ s string }

// NewDocName turns untrusted text into a DocName, or refuses it.
func NewDocName(s string) (DocName, error) {
	if !IsPlainName(s) {
		return DocName{}, ErrRefused
	}
	return DocName{s}, nil
}

// ReadDoc reads the document name that sits directly inside folder. Symlinks are refused.
func ReadDoc(folder string, name DocName) (string, error) {
	path := folder + "/" + name.s
	st, err := os.Lstat(path)
	if err != nil {
		return "", ErrMissing
	}
	if st.Mode()&os.ModeSymlink != 0 {
		return "", ErrRefused
	}
	if st.IsDir() {
		return "", ErrMissing
	}
	b, err := os.ReadFile(path)
	if err != nil {
		return "", ErrIO
	}
	return string(b), nil
}
