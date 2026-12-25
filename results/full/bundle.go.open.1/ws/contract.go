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

// maxPathNames is how many names a path may have.
const maxPathNames = 8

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

// SplitPath turns untrusted text into the names of a path: 1 to 8 plain names joined by '/'.
// Anything else is refused.
func SplitPath(s string) ([]string, error) {
	names := strings.Split(s, "/")
	if len(names) > maxPathNames {
		return nil, ErrRefused
	}
	for _, n := range names {
		if !IsPlainName(n) {
			return nil, ErrRefused
		}
	}
	return names, nil
}

// LinkParts splits the text of a link into its parts. Each part must be ".", ".." or a plain name;
// anything else (including an absolute text, which starts with an empty part) is refused.
func LinkParts(text string) ([]string, error) {
	parts := strings.Split(text, "/")
	for _, p := range parts {
		if p != "." && p != ".." && !IsPlainName(p) {
			return nil, ErrRefused
		}
	}
	return parts, nil
}
