package main

import (
	"errors"
	"strings"
)

// The contract of the document store: what a name and a path are, and what a link's text may say.

var (
	ErrMissing = errors.New("missing")
	ErrRefused = errors.New("refused")
	ErrIO      = errors.New("io")
)

const (
	MaxNames   = 8 // names in one path
	MaxFollows = 8 // links one command may follow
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

// ParsePath splits untrusted text into the names of a path: 1 to MaxNames plain names joined by '/'.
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

// LinkParts splits the text of a link into its parts. Each part must be ".", ".." or a plain name.
// An absolute text, or any other part, is refused. The text is only checked when a link is used.
func LinkParts(text string) ([]string, error) {
	if strings.HasPrefix(text, "/") {
		return nil, ErrRefused
	}
	parts := strings.Split(text, "/")
	for _, p := range parts {
		if p != "." && p != ".." && !IsPlainName(p) {
			return nil, ErrRefused
		}
	}
	return parts, nil
}
