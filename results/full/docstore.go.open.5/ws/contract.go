package main

import (
	"errors"
	"io/fs"
	"os"
	"strings"
)

// The contract of the document store: what a document path is, and how documents are read and saved.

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

// DocPath is up to MaxFolders folder names followed by a document name. Make one with NewDocPath.
type DocPath struct {
	folders []string
	name    string
}

// NewDocPath turns untrusted text into a DocPath, or refuses it.
// Backslashes count as '/', and one leading "./" is dropped. Every part must be a plain name.
func NewDocPath(raw string) (DocPath, error) {
	s := strings.ReplaceAll(raw, `\`, "/")
	s = strings.TrimPrefix(s, "./")
	parts := strings.Split(s, "/")
	if len(parts)-1 > MaxFolders {
		return DocPath{}, ErrRefused
	}
	for _, p := range parts {
		if !IsPlainName(p) {
			return DocPath{}, ErrRefused
		}
	}
	n := len(parts) - 1
	return DocPath{folders: parts[:n], name: parts[n]}, nil
}

// errNotFolder means a path exists but is not a folder (and not a symlink).
var errNotFolder = errors.New("not a folder")

// checkFolder looks at one folder path without following symlinks. It returns ErrRefused for a symlink,
// errNotFolder for something that is not a folder, an os.ErrNotExist error if nothing is there, or nil.
func checkFolder(path string) error {
	st, err := os.Lstat(path)
	if err != nil {
		return err
	}
	if st.Mode()&os.ModeSymlink != 0 {
		return ErrRefused
	}
	if !st.IsDir() {
		return errNotFolder
	}
	return nil
}

// ReadDoc reads the document at p under root. Symlinks anywhere on the path are refused, never followed.
func ReadDoc(root string, p DocPath) (string, error) {
	dir := root
	for _, f := range p.folders {
		dir += "/" + f
		err := checkFolder(dir)
		if errors.Is(err, ErrRefused) {
			return "", ErrRefused
		}
		if err != nil {
			return "", ErrMissing
		}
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

// WriteDoc saves text followed by a newline as the document at p under root.
// Missing folders are created. An older version is replaced. Symlinks are refused, never followed.
func WriteDoc(root string, p DocPath, text string) error {
	dir := root
	for _, f := range p.folders {
		dir += "/" + f
		err := checkFolder(dir)
		switch {
		case err == nil:
		case errors.Is(err, fs.ErrNotExist):
			if err := os.Mkdir(dir, 0o755); err != nil {
				return ErrIO
			}
		case errors.Is(err, ErrRefused), errors.Is(err, errNotFolder):
			return ErrRefused
		default:
			return ErrIO
		}
	}
	path := dir + "/" + p.name
	if st, err := os.Lstat(path); err == nil {
		if st.Mode()&os.ModeSymlink != 0 || st.IsDir() {
			return ErrRefused
		}
	} else if !errors.Is(err, fs.ErrNotExist) {
		return ErrIO
	}

	// Write to a temporary file in the same folder, then rename it over the old version.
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
	if werr == nil && cerr == nil {
		werr = os.Rename(tmpName, path)
	}
	if werr != nil || cerr != nil {
		os.Remove(tmpName)
		return ErrIO
	}
	return nil
}
