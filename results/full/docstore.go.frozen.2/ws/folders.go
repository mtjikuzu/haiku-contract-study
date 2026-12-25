package main

import (
	"errors"
	"io/fs"
	"os"
	"strings"
)

// maxFolders is how many folders a path may have above its document.
const maxFolders = 4

// ParsePath turns a client path such as "reports/2026/q3.txt" into its folder names and
// its document name. Backslashes are read as '/', and one leading "./" is dropped.
// Every part must be a plain name, so "..", absolute paths and empty parts are refused.
func ParsePath(raw string) ([]string, DocName, error) {
	s := strings.TrimPrefix(strings.ReplaceAll(raw, `\`, "/"), "./")
	parts := strings.Split(s, "/")
	if len(parts) > maxFolders+1 {
		return nil, DocName{}, ErrRefused
	}
	for _, p := range parts {
		if !IsPlainName(p) {
			return nil, DocName{}, ErrRefused
		}
	}
	doc, err := NewDocName(parts[len(parts)-1])
	if err != nil {
		return nil, DocName{}, err
	}
	return parts[:len(parts)-1], doc, nil
}

// folderDir returns the path of the folder reached by following folders down from root.
// Every level must be a real folder; symlinks are refused and never followed.
// If create is true, missing folders are made.
func folderDir(root string, folders []string, create bool) (string, error) {
	dir := root
	for _, f := range folders {
		dir = dir + "/" + f
		st, err := os.Lstat(dir)
		switch {
		case err == nil:
			if !st.IsDir() {
				// A symlink, or a file where a folder should be.
				return "", ErrRefused
			}
		case errors.Is(err, fs.ErrNotExist) && create:
			if err := os.Mkdir(dir, 0o755); err != nil {
				return "", ErrIO
			}
		case errors.Is(err, fs.ErrNotExist):
			return "", ErrMissing
		default:
			return "", ErrIO
		}
	}
	return dir, nil
}

// writeDoc replaces the file at final (inside dir) with data. It writes a temporary file
// in the same folder and renames it into place, so a half-written document is never seen.
func writeDoc(dir, final, data string) error {
	tmp, err := os.CreateTemp(dir, ".put-*")
	if err != nil {
		return err
	}
	name := tmp.Name()
	_, err = tmp.WriteString(data)
	if cerr := tmp.Close(); err == nil {
		err = cerr
	}
	if err == nil {
		err = os.Chmod(name, 0o644)
	}
	if err == nil {
		err = os.Rename(name, final)
	}
	if err != nil {
		os.Remove(name)
	}
	return err
}
