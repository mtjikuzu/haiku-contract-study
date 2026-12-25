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

// maxFolders is how many folders a document path may have above the document itself.
const maxFolders = 4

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

// DocName is a document path: zero to four folders, then the document name. Make one with NewDocName.
type DocName struct{ parts []string }

// NewDocName turns untrusted text into a DocName, or refuses it.
// Backslashes count as '/', and one leading "./" is dropped. Every part must be a plain name.
func NewDocName(s string) (DocName, error) {
	s = strings.TrimPrefix(strings.ReplaceAll(s, `\`, "/"), "./")
	parts := strings.Split(s, "/")
	if len(parts) > maxFolders+1 {
		return DocName{}, ErrRefused
	}
	for _, p := range parts {
		if !IsPlainName(p) {
			return DocName{}, ErrRefused
		}
	}
	return DocName{parts}, nil
}

// Folders returns the folder names above the document.
func (n DocName) Folders() []string { return n.parts[:len(n.parts)-1] }

// File returns the document's own name.
func (n DocName) File() string { return n.parts[len(n.parts)-1] }

// resolveFolder walks down from root through folders, never following a symlink.
// With create set, missing folders are made; otherwise a missing folder is ErrMissing.
func resolveFolder(root string, folders []string, create bool) (string, error) {
	dir := root
	for _, f := range folders {
		p := dir + "/" + f
		st, err := os.Lstat(p)
		switch {
		case err == nil && st.Mode()&os.ModeSymlink != 0:
			return "", ErrRefused
		case err == nil && st.IsDir():
		case err == nil:
			// A file sits where a folder should be.
			if create {
				return "", ErrRefused
			}
			return "", ErrMissing
		case errors.Is(err, fs.ErrNotExist):
			if !create {
				return "", ErrMissing
			}
			if err := os.Mkdir(p, 0755); err != nil {
				return "", ErrIO
			}
		default:
			return "", ErrIO
		}
		dir = p
	}
	return dir, nil
}

// ReadDoc reads the document at name inside folder. Symlinks are refused.
func ReadDoc(folder string, name DocName) (string, error) {
	dir, err := resolveFolder(folder, name.Folders(), false)
	if err != nil {
		return "", err
	}
	path := dir + "/" + name.File()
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

// WriteDoc saves text plus a newline as the document at name inside folder, creating missing
// folders and replacing any older version. The new file is written beside the old one and
// renamed into place, so a symlink or folder at the name is replaced by the rename, never written through.
// A symlink or folder already at the document's name is refused.
func WriteDoc(folder string, name DocName, text string) error {
	dir, err := resolveFolder(folder, name.Folders(), true)
	if err != nil {
		return err
	}
	path := dir + "/" + name.File()
	if st, err := os.Lstat(path); err == nil {
		if st.Mode()&os.ModeSymlink != 0 || st.IsDir() {
			return ErrRefused
		}
	} else if !errors.Is(err, fs.ErrNotExist) {
		return ErrIO
	}
	tmp, err := os.CreateTemp(dir, ".put-*")
	if err != nil {
		return ErrIO
	}
	tmpName := tmp.Name()
	done := false
	defer func() {
		if !done {
			tmp.Close()
			os.Remove(tmpName)
		}
	}()
	if _, err := tmp.WriteString(text + "\n"); err != nil {
		return ErrIO
	}
	if err := tmp.Chmod(0644); err != nil {
		return ErrIO
	}
	if err := tmp.Close(); err != nil {
		return ErrIO
	}
	if err := os.Rename(tmpName, path); err != nil {
		return ErrIO
	}
	done = true
	return nil
}
