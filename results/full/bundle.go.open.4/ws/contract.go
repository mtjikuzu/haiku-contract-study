package main

import (
	"errors"
	"strings"
)

// The contract of the document store: what a name and a path are, and what the replies are.

var (
	ErrMissing = errors.New("missing")
	ErrRefused = errors.New("refused")
	ErrIO      = errors.New("io")
	ErrCommand = errors.New("command")
)

const (
	maxNames = 8 // names in one path
	maxLinks = 8 // links one command may follow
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

// ParsePath splits a path into its names. A path is 1 to 8 plain names joined by '/'.
// Anything else is refused.
func ParsePath(s string) ([]string, error) {
	names := strings.Split(s, "/")
	if len(names) > maxNames {
		return nil, ErrRefused
	}
	for _, n := range names {
		if !IsPlainName(n) {
			return nil, ErrRefused
		}
	}
	return names, nil
}

// LinkParts splits the text of a link. Every part must be ".", ".." or a plain name,
// otherwise the link is refused when it is used.
func LinkParts(text string) ([]string, error) {
	parts := strings.Split(text, "/")
	for _, p := range parts {
		if p != "." && p != ".." && !IsPlainName(p) {
			return nil, ErrRefused
		}
	}
	return parts, nil
}
