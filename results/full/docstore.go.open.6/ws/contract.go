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

// DocPath is a document's path inside the store: zero to MaxFolders folders, then the document.
// Make one with NewDocPath.
type DocPath struct{ parts []string }

// NewDocPath turns untrusted text into a DocPath, or refuses it. Backslashes count as '/',
// and one leading "./" is dropped. Every part must pass IsPlainName, so "." and ".." are refused.
func NewDocPath(raw string) (DocPath, error) {
	s := strings.TrimPrefix(strings.ReplaceAll(raw, `\`, "/"), "./")
	parts := strings.Split(s, "/")
	if len(parts)-1 > MaxFolders {
		return DocPath{}, ErrRefused
	}
	for _, p := range parts {
		if !IsPlainName(p) {
			return DocPath{}, ErrRefused
		}
	}
	return DocPath{parts}, nil
}

func (p DocPath) folders() []string { return p.parts[:len(p.parts)-1] }
func (p DocPath) name() string      { return p.parts[len(p.parts)-1] }

// folderDir returns the folder that holds the document, walking from root one folder at a time.
// Any symlink in the walk is refused, and so is a file where a folder should be.
// If create is true, missing folders are made; otherwise a missing folder is ErrMissing.
func folderDir(root string, p DocPath, create bool) (string, error) {
	dir := root
	for _, f := range p.folders() {
		dir = dir + "/" + f
		st, err := os.Lstat(dir)
		switch {
		case err == nil:
			if st.Mode()&os.ModeSymlink != 0 || !st.IsDir() {
				return "", ErrRefused
			}
		case errors.Is(err, fs.ErrNotExist):
			if !create {
				return "", ErrMissing
			}
			if err := os.Mkdir(dir, 0o755); err != nil {
				return "", ErrIO
			}
		default:
			return "", ErrIO
		}
	}
	return dir, nil
}

// ReadDoc reads the document at p under root. Symlinks are refused, never followed.
func ReadDoc(root string, p DocPath) (string, error) {
	dir, err := folderDir(root, p, false)
	if err != nil {
		return "", err
	}
	path := dir + "/" + p.name()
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

// WriteDoc saves text followed by a newline as the document at p under root.
// Missing folders are created. An existing document is replaced whole, through a temporary
// file and a rename, so a reader never sees half of it. A symlink or folder at the path is refused.
func WriteDoc(root string, p DocPath, text string) error {
	dir, err := folderDir(root, p, true)
	if err != nil {
		return err
	}
	path := dir + "/" + p.name()
	st, err := os.Lstat(path)
	switch {
	case err == nil:
		if st.Mode()&os.ModeSymlink != 0 || st.IsDir() {
			return ErrRefused
		}
	case !errors.Is(err, fs.ErrNotExist):
		return ErrIO
	}
	// The temporary name starts with a dot, so it can never be a document name.
	tmp, err := os.CreateTemp(dir, ".put-*")
	if err != nil {
		return ErrIO
	}
	tmpName := tmp.Name()
	_, werr := tmp.WriteString(text + "\n")
	cerr := tmp.Close()
	if werr != nil || cerr != nil || os.Chmod(tmpName, 0o644) != nil || os.Rename(tmpName, path) != nil {
		os.Remove(tmpName)
		return ErrIO
	}
	return nil
}
