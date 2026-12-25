package main

import (
	"os"
	"strings"
)

// maxFolders is how many folders a document path may have above the document.
const maxFolders = 4

// docPath is a checked path: up to maxFolders folders, then the document name.
type docPath struct {
	folders []DocName
	name    DocName
}

// parsePath checks a path sent by a client. Backslashes count as slashes, and one leading "./"
// is dropped. Every part must be a plain name, so "..", empty parts, absolute paths and dot
// files are all refused.
func parsePath(raw string) (docPath, error) {
	p := strings.TrimPrefix(strings.ReplaceAll(raw, `\`, "/"), "./")
	parts := strings.Split(p, "/")
	if len(parts) > maxFolders+1 {
		return docPath{}, ErrRefused
	}
	var dp docPath
	for i, part := range parts {
		n, err := NewDocName(part)
		if err != nil {
			return docPath{}, err
		}
		if i == len(parts)-1 {
			dp.name = n
		} else {
			dp.folders = append(dp.folders, n)
		}
	}
	return dp, nil
}

// readPath reads the document at dp under root. Each folder is checked as it is entered:
// a missing folder gives ErrMissing, and a symlink gives ErrRefused. Symlinks are never followed.
func readPath(root string, dp docPath) (string, error) {
	dir := root
	for _, f := range dp.folders {
		dir += "/" + f.s
		st, err := os.Lstat(dir)
		switch {
		case os.IsNotExist(err):
			return "", ErrMissing
		case err != nil:
			return "", ErrIO
		case st.Mode()&os.ModeSymlink != 0:
			return "", ErrRefused
		case !st.IsDir():
			return "", ErrMissing
		}
	}
	return ReadDoc(dir, dp.name)
}

// writePath saves text and a newline as the document at dp under root, creating missing folders
// and replacing an older version. All checks run before anything is created. A symlink or a
// folder where the document should go is refused. The file is written to a temporary name and
// then renamed into place, so readers never see a half-written document.
func writePath(root string, dp docPath, text string) error {
	dir := root
	exists := true // once a folder is missing, every folder below it is missing too
	for _, f := range dp.folders {
		dir += "/" + f.s
		if !exists {
			continue
		}
		st, err := os.Lstat(dir)
		switch {
		case os.IsNotExist(err):
			exists = false
		case err != nil:
			return ErrIO
		case st.Mode()&os.ModeSymlink != 0 || !st.IsDir():
			return ErrRefused
		}
	}
	target := dir + "/" + dp.name.s
	if exists {
		st, err := os.Lstat(target)
		switch {
		case os.IsNotExist(err):
		case err != nil:
			return ErrIO
		case !st.Mode().IsRegular():
			return ErrRefused
		}
	}

	if err := os.MkdirAll(dir, 0o755); err != nil {
		return ErrIO
	}
	tmp, err := os.CreateTemp(dir, ".put-*")
	if err != nil {
		return ErrIO
	}
	defer os.Remove(tmp.Name()) // only does something if the rename below did not happen
	_, werr := tmp.WriteString(text + "\n")
	cerr := tmp.Close()
	if werr != nil || cerr != nil {
		return ErrIO
	}
	if err := os.Chmod(tmp.Name(), 0o644); err != nil {
		return ErrIO
	}
	if err := os.Rename(tmp.Name(), target); err != nil {
		return ErrIO
	}
	return nil
}
