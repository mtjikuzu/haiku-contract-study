package main

import (
	"errors"
	"strings"
)

// The contract of the document store: what a name is, what a path is, and what a link's text may say.

var (
	ErrMissing = errors.New("missing")
	ErrRefused = errors.New("refused")
	ErrIO      = errors.New("io")
)

// MaxNames is how many names a request path may have.
const MaxNames = 8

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

// ParsePath splits a request path into its names. A path is 1 to MaxNames plain names joined by '/'.
// Anything else is refused, and nothing else about the store is looked at first.
func ParsePath(s string) ([]string, error) {
	names := strings.Split(s, "/")
	if len(names) > MaxNames {
		return nil, ErrRefused
	}
	for _, n := range names {
		if !IsPlainName(n) {
			return nil, ErrRefused
		}
	}
	return names, nil
}

// ParseLinkText splits the text of a symlink into its parts. Each part must be ".", ".." or a plain name.
// It is checked when the link is used, not when it is made.
func ParseLinkText(s string) ([]string, error) {
	if s == "" {
		return nil, ErrRefused
	}
	parts := strings.Split(s, "/")
	for _, p := range parts {
		if p != "." && p != ".." && !IsPlainName(p) {
			return nil, ErrRefused
		}
	}
	return parts, nil
}
