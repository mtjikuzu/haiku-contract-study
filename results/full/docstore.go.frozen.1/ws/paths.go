package main

import (
	"errors"
	"io/fs"
	"os"
	"strings"
)

// maxFolders is how many folders a client path may have above the document.
const maxFolders = 4

// docPath is a client path that has been checked part by part.
type docPath struct {
	folders []string // each one a plain name, outermost first
	name    DocName  // the document, directly inside the last folder
}

// parsePath accepts "a/b/doc.txt", "a\b\doc.txt" and "./a/b/doc.txt".
// Every part must be a plain name, so "..", empty parts and absolute paths are refused.
func parsePath(raw string) (docPath, error) {
	s := strings.TrimPrefix(strings.ReplaceAll(raw, `\`, "/"), "./")
	parts := strings.Split(s, "/")
	if len(parts) > maxFolders+1 {
		return docPath{}, ErrRefused
	}
	folders := parts[:len(parts)-1]
	for _, f := range folders {
		if !IsPlainName(f) {
			return docPath{}, ErrRefused
		}
	}
	name, err := NewDocName(parts[len(parts)-1])
	if err != nil {
		return docPath{}, err
	}
	return docPath{folders: folders, name: name}, nil
}

// folderFor walks the folders under root one at a time and returns the path of the last one.
// A symlink, or anything that is not a folder, is refused and never followed.
// If create is true, missing folders are made; otherwise a missing folder is ErrMissing.
func folderFor(root string, folders []string, create bool) (string, error) {
	cur := root
	for _, f := range folders {
		next := cur + "/" + f
		st, err := os.Lstat(next)
		switch {
		case errors.Is(err, fs.ErrNotExist):
			if !create {
				return "", ErrMissing
			}
			if err := os.Mkdir(next, 0o755); err != nil {
				return "", ErrIO
			}
		case err != nil:
			return "", ErrIO
		case st.Mode()&os.ModeSymlink != 0 || !st.IsDir():
			return "", ErrRefused
		}
		cur = next
	}
	return cur, nil
}
