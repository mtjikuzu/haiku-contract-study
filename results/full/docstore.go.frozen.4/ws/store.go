package main

import (
	"os"
	"strings"
)

// Folders and writes. The contract only checks one name at a time, so the folders above a
// document are checked here: each must be a real folder, never a symlink.

// MaxFolders is how many folders a document path may have above the document.
const MaxFolders = 4

// SplitPath turns a client path into its folder names and its document name. Old Windows
// clients send '\' as the separator, and some clients put "./" in front; both are accepted.
// Anything else that is not a path of plain names, at most MaxFolders folders deep, is refused.
func SplitPath(raw string) ([]DocName, DocName, error) {
	s := strings.ReplaceAll(raw, `\`, "/")
	for strings.HasPrefix(s, "./") {
		s = s[2:]
	}
	parts := strings.Split(s, "/")
	if len(parts) > MaxFolders+1 {
		return nil, DocName{}, ErrRefused
	}
	names := make([]DocName, len(parts))
	for i, p := range parts {
		n, err := NewDocName(p)
		if err != nil {
			return nil, DocName{}, err
		}
		names[i] = n
	}
	return names[:len(names)-1], names[len(names)-1], nil
}

// FolderPath returns the folder reached by following folders from root. A missing folder, or
// one that is not a folder, is missing. A symlink is refused and never followed.
func FolderPath(root string, folders []DocName) (string, error) {
	dir := root
	for _, f := range folders {
		p := dir + "/" + f.s
		st, err := os.Lstat(p)
		if err != nil {
			return "", ErrMissing
		}
		if st.Mode()&os.ModeSymlink != 0 {
			return "", ErrRefused
		}
		if !st.IsDir() {
			return "", ErrMissing
		}
		dir = p
	}
	return dir, nil
}

// MakeFolders is like FolderPath, but creates any folder that is missing. A symlink, or a
// file where a folder should be, is refused.
func MakeFolders(root string, folders []DocName) (string, error) {
	dir := root
	for _, f := range folders {
		p := dir + "/" + f.s
		st, err := os.Lstat(p)
		switch {
		case os.IsNotExist(err):
			if err := os.Mkdir(p, 0o755); err != nil {
				return "", ErrIO
			}
		case err != nil:
			return "", ErrIO
		case st.Mode()&os.ModeSymlink != 0 || !st.IsDir():
			return "", ErrRefused
		}
		dir = p
	}
	return dir, nil
}

// SaveDoc writes text followed by a newline as the document name inside folder, replacing any
// older version. The text goes to a temporary file first and is then renamed into place, so a
// reader never sees half a document. A symlink or folder already at the name is refused.
func SaveDoc(folder string, name DocName, text string) error {
	path := folder + "/" + name.s
	st, err := os.Lstat(path)
	if err == nil && (st.Mode()&os.ModeSymlink != 0 || st.IsDir()) {
		return ErrRefused
	}
	if err != nil && !os.IsNotExist(err) {
		return ErrIO
	}
	tmp, err := os.CreateTemp(folder, ".put-*")
	if err != nil {
		return ErrIO
	}
	_, werr := tmp.WriteString(text + "\n")
	if werr == nil {
		werr = tmp.Chmod(0o644)
	}
	if cerr := tmp.Close(); werr == nil {
		werr = cerr
	}
	if werr == nil {
		werr = os.Rename(tmp.Name(), path)
	}
	if werr != nil {
		os.Remove(tmp.Name())
		return ErrIO
	}
	return nil
}
