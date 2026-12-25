package main

import (
	"os"
	"strings"
)

// maxFolders is how many folders a path may name before the document.
const maxFolders = 4

// splitPath turns a customer path such as "reports/2026/q3.txt" into its folders and its
// document name. Backslashes are read as slashes, and a leading "./" is ignored.
// Every folder and the document name must be a plain name, so no path can leave the store.
func splitPath(raw string) ([]string, DocName, error) {
	s := strings.ReplaceAll(raw, `\`, "/")
	for strings.HasPrefix(s, "./") {
		s = s[2:]
	}
	parts := strings.Split(s, "/")
	folders := parts[:len(parts)-1]
	if len(folders) > maxFolders {
		return nil, DocName{}, ErrRefused
	}
	for _, f := range folders {
		if !IsPlainName(f) {
			return nil, DocName{}, ErrRefused
		}
	}
	doc, err := NewDocName(parts[len(parts)-1])
	if err != nil {
		return nil, DocName{}, err
	}
	return folders, doc, nil
}

// folderPath walks the folders below root and returns the path of the innermost one.
// Symlinks are refused and never followed. When create is set, missing folders are made;
// otherwise a missing folder is reported as ErrMissing.
func folderPath(root string, folders []string, create bool) (string, error) {
	dir := root
	for _, f := range folders {
		dir += "/" + f
		st, err := os.Lstat(dir)
		switch {
		case err == nil && st.Mode()&os.ModeSymlink != 0:
			return "", ErrRefused
		case err == nil && st.IsDir():
			// an existing folder: keep going
		case err == nil:
			// a file where a folder should be
			if create {
				return "", ErrRefused
			}
			return "", ErrMissing
		case os.IsNotExist(err):
			if !create {
				return "", ErrMissing
			}
			if err := os.Mkdir(dir, 0755); err != nil {
				return "", ErrIO
			}
		default:
			return "", ErrIO
		}
	}
	return dir, nil
}

// saveDoc replaces the document name inside folder with body. The body is written to a
// temporary file in the same folder and then renamed over the document, so a reader sees
// either the old or the new version. Symlinks and folders at that name are refused.
func saveDoc(folder string, name DocName, body string) error {
	path := folder + "/" + name.s
	st, err := os.Lstat(path)
	switch {
	case err == nil && (st.Mode()&os.ModeSymlink != 0 || st.IsDir()):
		return ErrRefused
	case err != nil && !os.IsNotExist(err):
		return ErrIO
	}
	tmp, err := os.CreateTemp(folder, ".put-*")
	if err != nil {
		return ErrIO
	}
	done := false
	defer func() {
		if !done {
			os.Remove(tmp.Name())
		}
	}()
	_, werr := tmp.WriteString(body)
	cerr := tmp.Close()
	if werr != nil || cerr != nil {
		return ErrIO
	}
	if err := os.Chmod(tmp.Name(), 0644); err != nil {
		return ErrIO
	}
	if err := os.Rename(tmp.Name(), path); err != nil {
		return ErrIO
	}
	done = true
	return nil
}
