package main

import (
	"errors"
	"strings"
)

// The contract of the document store: what a path is, what a link's text may hold, and the limits.

var (
	ErrMissing = errors.New("missing")
	ErrRefused = errors.New("refused")
	ErrIO      = errors.New("io")
)

const (
	MaxPathNames = 8 // names in one path
	MaxLinks     = 8 // links one command may follow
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

// NewPath turns untrusted text such as "reports/2026/q3.txt" into the names of a path, or refuses it.
// A path is 1 to MaxPathNames plain names joined by '/'.
func NewPath(s string) ([]string, error) {
	names := strings.Split(s, "/")
	if len(names) > MaxPathNames {
		return nil, ErrRefused
	}
	for _, n := range names {
		if !IsPlainName(n) {
			return nil, ErrRefused
		}
	}
	return names, nil
}

// IsLinkPart reports whether one part of a link's text is allowed: ".", ".." or a plain name.
func IsLinkPart(s string) bool {
	return s == "." || s == ".." || IsPlainName(s)
}

// NewLinkTarget checks the text given to `link`. It must be relative and not empty. Its parts
// are checked when the link is used, not here.
func NewLinkTarget(s string) (string, error) {
	if s == "" || strings.HasPrefix(s, "/") || strings.ContainsRune(s, 0) {
		return "", ErrRefused
	}
	return s, nil
}
