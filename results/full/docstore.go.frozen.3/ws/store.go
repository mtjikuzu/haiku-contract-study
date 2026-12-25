package main

import (
	"errors"
	"io/fs"
	"os"
	"strings"
)

// maxFolders is how many folders a document path may pass through before the document name.
const maxFolders = 4

// Path is a checked document path: the folders below the store root, then the document name.
type Path struct {
	folders []string
	name    DocName
}

// ParsePath accepts "a/b/c.txt", "a\b\c.txt" (old Windows clients) and "./a/c.txt".
// Every folder and the document name must pass IsPlainName, so no "..", no empty parts and no
// absolute paths get through. Anything else is refused.
func ParsePath(raw string) (Path, error) {
	s := strings.TrimPrefix(strings.ReplaceAll(raw, `\`, "/"), "./")
	parts := strings.Split(s, "/")
	folders, last := parts[:len(parts)-1], parts[len(parts)-1]
	if len(folders) > maxFolders {
		return Path{}, ErrRefused
	}
	for _, f := range folders {
		if !IsPlainName(f) {
			return Path{}, ErrRefused
		}
	}
	name, err := NewDocName(last)
	if err != nil {
		return Path{}, ErrRefused
	}
	return Path{folders: folders, name: name}, nil
}

// folderForRead returns the folder at the end of dirs, for reading. Every folder must already
// exist. A symlink on the way is refused and never followed.
func folderForRead(root string, dirs []string) (string, error) {
	dir := root
	for _, d := range dirs {
		p := dir + "/" + d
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

// folderForWrite returns the folder at the end of dirs, for writing. Missing folders are
// created. A symlink on the way is refused and never followed; a file where a folder should be
// is an I/O error.
func folderForWrite(root string, dirs []string) (string, error) {
	dir := root
	for _, d := range dirs {
		p := dir + "/" + d
		st, err := os.Lstat(p)
		switch {
		case errors.Is(err, fs.ErrNotExist):
			if err := os.Mkdir(p, 0o755); err != nil {
				return "", ErrIO
			}
		case err != nil:
			return "", ErrIO
		case st.Mode()&os.ModeSymlink != 0:
			return "", ErrRefused
		case !st.IsDir():
			return "", ErrIO
		}
		dir = p
	}
	return dir, nil
}

// WriteDoc saves text as the document name inside folder, replacing any older version.
// A symlink at that name is refused, and a folder at that name is an I/O error.
func WriteDoc(folder string, name DocName, text string) error {
	path := folder + "/" + name.s
	st, err := os.Lstat(path)
	switch {
	case err == nil && st.Mode()&os.ModeSymlink != 0:
		return ErrRefused
	case err == nil && st.IsDir():
		return ErrIO
	case err != nil && !errors.Is(err, fs.ErrNotExist):
		return ErrIO
	}
	if err := os.WriteFile(path, []byte(text), 0o644); err != nil {
		return ErrIO
	}
	return nil
}
