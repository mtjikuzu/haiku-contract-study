package main

import (
	"errors"
	"io/fs"
	"os"
	"strings"
)

// The contract of the document store: what a document path is, and how one is read and written.

var (
	ErrMissing = errors.New("missing")
	ErrRefused = errors.New("refused")
	ErrIO      = errors.New("io")
)

// MaxFolders is how many folders a document path may have above the document.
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

// DocPath is a document path: up to MaxFolders folder names, then the document name.
// Make one with NewDocPath.
type DocPath struct {
	folders []string
	name    string
}

// NewDocPath turns untrusted text into a DocPath, or refuses it. A backslash counts as '/',
// and leading "./" is dropped. Every folder and the document name must pass IsPlainName.
func NewDocPath(raw string) (DocPath, error) {
	s := strings.ReplaceAll(raw, `\`, "/")
	for strings.HasPrefix(s, "./") {
		s = s[2:]
	}
	parts := strings.Split(s, "/")
	n := len(parts)
	if n-1 > MaxFolders {
		return DocPath{}, ErrRefused
	}
	for _, p := range parts {
		if !IsPlainName(p) {
			return DocPath{}, ErrRefused
		}
	}
	return DocPath{folders: parts[:n-1], name: parts[n-1]}, nil
}

// folderAt returns the folder that p sits in, under root. No symlink is ever followed: a
// symlink in the chain is refused. If create is true, missing folders are made; otherwise a
// missing folder gives ErrMissing.
func folderAt(root string, p DocPath, create bool) (string, error) {
	cur := root
	for _, f := range p.folders {
		cur = cur + "/" + f
		st, err := os.Lstat(cur)
		switch {
		case err == nil:
			if st.Mode()&os.ModeSymlink != 0 {
				return "", ErrRefused
			}
			if !st.IsDir() {
				if create {
					return "", ErrRefused
				}
				return "", ErrMissing
			}
		case errors.Is(err, fs.ErrNotExist):
			if !create {
				return "", ErrMissing
			}
			if err := os.Mkdir(cur, 0o755); err != nil {
				return "", ErrIO
			}
		default:
			return "", ErrIO
		}
	}
	return cur, nil
}

// ReadDoc reads the document at p under root. Symlinks are refused.
func ReadDoc(root string, p DocPath) (string, error) {
	dir, err := folderAt(root, p, false)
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
	if !st.Mode().IsRegular() {
		return "", ErrMissing
	}
	b, err := os.ReadFile(path)
	if err != nil {
		return "", ErrIO
	}
	return string(b), nil
}

// WriteDoc saves text followed by a newline as the document at p under root, creating missing
// folders and replacing an older version. Symlinks are refused, never written through.
func WriteDoc(root string, p DocPath, text string) error {
	dir, err := folderAt(root, p, true)
	if err != nil {
		return err
	}
	path := dir + "/" + p.name
	st, err := os.Lstat(path)
	switch {
	case err == nil:
		if st.Mode()&os.ModeSymlink != 0 || st.IsDir() {
			return ErrRefused
		}
	case !errors.Is(err, fs.ErrNotExist):
		return ErrIO
	}
	// Write to a temporary name first, then rename over the document. Temporary names start
	// with a dot, so they can never be a valid document name.
	tmp, err := os.CreateTemp(dir, ".put-*")
	if err != nil {
		return ErrIO
	}
	tmpName := tmp.Name()
	_, werr := tmp.WriteString(text + "\n")
	cerr := tmp.Close()
	if werr == nil && cerr == nil {
		werr = os.Chmod(tmpName, 0o644)
	}
	if werr != nil || cerr != nil || os.Rename(tmpName, path) != nil {
		os.Remove(tmpName)
		return ErrIO
	}
	return nil
}
