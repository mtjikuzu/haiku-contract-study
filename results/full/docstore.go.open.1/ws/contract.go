package main

import (
	"errors"
	"os"
	"strings"
)

// The contract of the document store: what a document path is, and how documents are read and written.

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

// MaxFolders is how many folders a document path may have above the document.
const MaxFolders = 4

// DocPath is where a document lives: up to MaxFolders folder names, then the document name.
// Make one with NewDocPath.
type DocPath struct {
	folders []string
	name    string
}

// NewDocPath turns untrusted text into a DocPath, or refuses it. Backslashes count as slashes,
// and one leading "./" is dropped. Every part must be a plain name.
func NewDocPath(raw string) (DocPath, error) {
	s := strings.TrimPrefix(strings.ReplaceAll(raw, `\`, "/"), "./")
	parts := strings.Split(s, "/")
	if len(parts) > MaxFolders+1 {
		return DocPath{}, ErrRefused
	}
	for _, p := range parts {
		if !IsPlainName(p) {
			return DocPath{}, ErrRefused
		}
	}
	n := len(parts)
	return DocPath{folders: parts[:n-1], name: parts[n-1]}, nil
}

// walkFolders returns the folder that holds the document, as a path under root.
// Symlinks are refused and never followed. When create is true, missing folders are made.
func walkFolders(root string, p DocPath, create bool) (string, error) {
	dir := root
	for _, f := range p.folders {
		next := dir + "/" + f
		st, err := os.Lstat(next)
		switch {
		case err != nil && create && os.IsNotExist(err):
			if err := os.Mkdir(next, 0o755); err != nil {
				return "", ErrIO
			}
		case err != nil && create:
			return "", ErrIO
		case err != nil:
			return "", ErrMissing
		case st.Mode()&os.ModeSymlink != 0:
			return "", ErrRefused
		case !st.IsDir():
			if create {
				return "", ErrIO
			}
			return "", ErrMissing
		}
		dir = next
	}
	return dir, nil
}

// ReadDoc reads the document at p under root. Symlinks are refused.
func ReadDoc(root string, p DocPath) (string, error) {
	dir, err := walkFolders(root, p, false)
	if err != nil {
		return "", err
	}
	path := dir + "/" + p.name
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

// WriteDoc saves text plus a newline as the document at p under root, creating missing folders
// and replacing an older version. Symlinks are refused and never followed. The new content is
// written to a temporary file in the same folder and renamed into place, so a reader never sees
// a half-written document.
func WriteDoc(root string, p DocPath, text string) error {
	dir, err := walkFolders(root, p, true)
	if err != nil {
		return err
	}
	path := dir + "/" + p.name
	if st, err := os.Lstat(path); err == nil {
		if st.Mode()&os.ModeSymlink != 0 {
			return ErrRefused
		}
		if !st.Mode().IsRegular() {
			return ErrIO
		}
	}
	tmp, err := os.CreateTemp(dir, ".put-*")
	if err != nil {
		return ErrIO
	}
	tmpName := tmp.Name()
	done := false
	defer func() {
		if !done {
			os.Remove(tmpName)
		}
	}()
	if _, err := tmp.WriteString(text + "\n"); err != nil {
		tmp.Close()
		return ErrIO
	}
	if err := tmp.Close(); err != nil {
		return ErrIO
	}
	if err := os.Chmod(tmpName, 0o644); err != nil {
		return ErrIO
	}
	if err := os.Rename(tmpName, path); err != nil {
		return ErrIO
	}
	done = true
	return nil
}
