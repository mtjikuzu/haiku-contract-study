package main

import (
	"errors"
	"strings"
)

// The contract of the document store: what a name is, and what the replies mean.

var (
	ErrMissing = errors.New("missing")
	ErrRefused = errors.New("refused")
	ErrIO      = errors.New("io")
)

// maxNames is the most names a path may have.
const maxNames = 8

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

// DocPath is the path of an entry in the store: 1 to 8 plain names, with '/' between them.
// Make one with NewDocPath.
type DocPath []string

// NewDocPath turns untrusted text into a DocPath, or refuses it.
func NewDocPath(s string) (DocPath, error) {
	parts := strings.Split(s, "/")
	if len(parts) > maxNames {
		return nil, ErrRefused
	}
	for _, p := range parts {
		if !IsPlainName(p) {
			return nil, ErrRefused
		}
	}
	return DocPath(parts), nil
}
