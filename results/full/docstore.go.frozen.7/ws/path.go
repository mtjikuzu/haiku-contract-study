package main

import (
	"os"
	"strings"
)

// maxFolders is how many folders a document path may have above the document itself.
const maxFolders = 4

// parsePath turns a client path such as reports/2026/q3.txt into its folders and document name.
// '/' and '\' both separate parts, and one leading "./" is ignored. Every part must be a plain name,
// so '..', empty parts and absolute paths are refused.
func parsePath(raw string) ([]DocName, DocName, error) {
	p := strings.TrimPrefix(strings.ReplaceAll(raw, `\`, "/"), "./")
	parts := strings.Split(p, "/")
	if len(parts) > maxFolders+1 {
		return nil, DocName{}, ErrRefused
	}
	names := make([]DocName, 0, len(parts))
	for _, part := range parts {
		n, err := NewDocName(part)
		if err != nil {
			return nil, DocName{}, err
		}
		names = append(names, n)
	}
	last := len(names) - 1
	return names[:last], names[last], nil
}

// openFolder returns the folder that folders name under root. Every folder on the way must be a
// real directory: a symlink, or a file in the way, is refused and never followed. When create is
// true, missing folders are made; otherwise a missing folder gives ErrMissing.
func openFolder(root string, folders []DocName, create bool) (string, error) {
	dir := root
	for _, f := range folders {
		dir += "/" + f.s
		st, err := os.Lstat(dir)
		if err == nil {
			if st.Mode()&os.ModeSymlink != 0 {
				return "", ErrRefused
			}
			if st.IsDir() {
				continue
			}
			if create {
				return "", ErrRefused
			}
			return "", ErrMissing
		}
		if !create {
			return "", ErrMissing
		}
		if err := os.Mkdir(dir, 0o755); err != nil {
			return "", ErrIO
		}
	}
	return dir, nil
}
