package main

import (
	"errors"
	"io/fs"
	"os"
	"strings"
)

// The contract of the document store: what a document path is, and how documents are read and written.

var (
	ErrMissing = errors.New("missing")
	ErrRefused = errors.New("refused")
	ErrIO      = errors.New("io")
)

// MaxFolders is how many folder names a path may have before its document name.
const MaxFolders = 4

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

// DocPath is the location of one document: up to MaxFolders folder names, then the document name.
// Make one with NewDocPath.
type DocPath struct {
	folders []string
	name    string
}

// NewDocPath turns untrusted text into a DocPath, or refuses it.
// '/' and '\' both separate parts, and one leading "./" is allowed.
// Every part must be a plain name, so "", ".", ".." and absolute paths are refused.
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

// folderOf returns the folder that holds p's document, under root. Every folder on the way is
// checked with Lstat, so symlinks are never followed. With create set, missing folders are made.
func folderOf(root string, p DocPath, create bool) (string, error) {
	dir := root
	for _, f := range p.folders {
		dir += "/" + f
		st, err := os.Lstat(dir)
		if errors.Is(err, fs.ErrNotExist) {
			if !create {
				return "", ErrMissing
			}
			if err := os.Mkdir(dir, 0o755); err != nil {
				return "", ErrIO
			}
			continue
		}
		if err != nil {
			return "", ErrIO
		}
		if st.Mode()&os.ModeSymlink != 0 {
			return "", ErrRefused
		}
		if !st.IsDir() {
			if create {
				return "", ErrRefused // a file is in the way of a folder
			}
			return "", ErrMissing
		}
	}
	return dir, nil
}

// ReadDoc reads the document at p under root. Symlinks are refused.
func ReadDoc(root string, p DocPath) (string, error) {
	dir, err := folderOf(root, p, false)
	if err != nil {
		return "", err
	}
	path := dir + "/" + p.name
	st, err := os.Lstat(path)
	if errors.Is(err, fs.ErrNotExist) {
		return "", ErrMissing
	}
	if err != nil {
		return "", ErrIO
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

// WriteDoc saves text as the document at p under root, creating missing folders and replacing
// any older version. Symlinks and folders are refused as the target. The new content goes to a
// temporary file in the same folder first and is then renamed over the target, so a reader sees
// either the old version or the new one.
func WriteDoc(root string, p DocPath, text string) error {
	dir, err := folderOf(root, p, true)
	if err != nil {
		return err
	}
	path := dir + "/" + p.name
	st, err := os.Lstat(path)
	switch {
	case errors.Is(err, fs.ErrNotExist):
	case err != nil:
		return ErrIO
	case st.Mode()&os.ModeSymlink != 0 || st.IsDir():
		return ErrRefused
	}

	tmp, err := os.CreateTemp(dir, ".put-*")
	if err != nil {
		return ErrIO
	}
	defer os.Remove(tmp.Name()) // no-op once the rename has succeeded
	_, werr := tmp.WriteString(text)
	cerr := tmp.Close()
	if werr != nil || cerr != nil {
		return ErrIO
	}
	if err := os.Chmod(tmp.Name(), 0o644); err != nil {
		return ErrIO
	}
	if err := os.Rename(tmp.Name(), path); err != nil {
		return ErrIO
	}
	return nil
}
