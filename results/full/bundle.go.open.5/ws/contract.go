package main

import (
	"errors"
	"strings"
)

// The contract of the document store: what names, paths and links are, and what each reply means.

var (
	ErrMissing = errors.New("missing")
	ErrRefused = errors.New("refused")
	ErrIO      = errors.New("io")
)

const (
	// MaxPathNames is how many names a customer path may have.
	MaxPathNames = 8
	// MaxLinks is how many symlinks one command may follow. Needing more is refused.
	MaxLinks = 8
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

// ParsePath turns customer text into the names of a path: 1 to 8 plain names joined by '/'.
// Anything else is refused.
func ParsePath(s string) ([]string, error) {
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

// CheckLinkTarget refuses a link target that can never be a link: empty, absolute, or holding a NUL byte.
// Its parts are checked when the link is used, by ParseLinkText.
func CheckLinkTarget(s string) error {
	if s == "" || strings.HasPrefix(s, "/") || strings.ContainsRune(s, 0) {
		return ErrRefused
	}
	return nil
}

// ParseLinkText splits the text of a link that is being used. The text must be relative, and each
// part must be '.', '..' or a plain name. Any other part refuses the link.
func ParseLinkText(s string) ([]string, error) {
	if err := CheckLinkTarget(s); err != nil {
		return nil, err
	}
	parts := strings.Split(s, "/")
	for _, p := range parts {
		if p != "." && p != ".." && !IsPlainName(p) {
			return nil, ErrRefused
		}
	}
	return parts, nil
}
