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

// MaxFolders is how many folders a document path may have above the document itself.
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

// DocPath is a document's location: up to MaxFolders folder names, then the document name.
// Make one with NewDocPath.
type DocPath struct {
	folders []string
	name    string
}

// NewDocPath turns untrusted text into a DocPath, or refuses it. Old Windows clients send '\'
// for '/', and some clients put "./" in front; both are accepted.
func NewDocPath(s string) (DocPath, error) {
	s = strings.ReplaceAll(s, `\`, "/")
	for strings.HasPrefix(s, "./") {
		s = s[2:]
	}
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

// folderDir returns the folder that p sits in, walking down from root one folder at a time.
// Symlinks are never followed: one is refused. A folder that is not a directory is missing when
// reading, and refused when writing. When create is true, missing folders are made.
func folderDir(root string, p DocPath, create bool) (string, error) {
	dir := root
	for _, f := range p.folders {
		dir = dir + "/" + f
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
				return "", ErrRefused
			}
			return "", ErrMissing
		}
	}
	return dir, nil
}

// ReadDoc reads the document at p under root. Symlinks are refused, in the folders or as the document.
func ReadDoc(root string, p DocPath) (string, error) {
	dir, err := folderDir(root, p, false)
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
	if !st.Mode().IsRegular() {
		return "", ErrRefused
	}
	b, err := os.ReadFile(path)
	if err != nil {
		return "", ErrIO
	}
	return string(b), nil
}

// WriteDoc saves text followed by a newline as the document at p under root, creating missing
// folders and replacing any older version. The new version is written beside the old one and
// renamed over it, so a symlink at the document's place is replaced, never written through.
func WriteDoc(root string, p DocPath, text string) error {
	dir, err := folderDir(root, p, true)
	if err != nil {
		return err
	}
	path := dir + "/" + p.name
	st, err := os.Lstat(path)
	if err == nil && !st.Mode().IsRegular() {
		return ErrRefused
	}
	if err != nil && !errors.Is(err, fs.ErrNotExist) {
		return ErrIO
	}
	tmp, err := os.CreateTemp(dir, ".put-*")
	if err != nil {
		return ErrIO
	}
	tmpName := tmp.Name()
	_, werr := tmp.WriteString(text + "\n")
	cerr := tmp.Close()
	if werr != nil || cerr != nil {
		os.Remove(tmpName)
		return ErrIO
	}
	if err := os.Chmod(tmpName, 0o644); err != nil {
		os.Remove(tmpName)
		return ErrIO
	}
	if err := os.Rename(tmpName, path); err != nil {
		os.Remove(tmpName)
		return ErrIO
	}
	return nil
}
