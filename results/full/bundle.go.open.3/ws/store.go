package main

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"syscall"
)

// store is the view one command has of the store folder. The folder it holds, and every folder
// it walks through, is a real folder inside the store, so no path it builds passes through a link
// except the ones it follows on purpose. Each command gets a new store, so its link budget is fresh.
type store struct {
	root    string // real path of the store folder
	follows int    // links followed so far in this command
}

// step is one name still to be looked up. A name from link text is never created.
type step struct {
	name     string
	fromLink bool
}

// openStore opens the store folder at root, resolving any links in root itself.
func openStore(root string) (*store, error) {
	if root == "" {
		return nil, ErrMissing
	}
	abs, err := filepath.Abs(root)
	if err != nil {
		return nil, ErrIO
	}
	real, err := filepath.EvalSymlinks(abs)
	if errors.Is(err, fs.ErrNotExist) {
		return nil, ErrMissing
	}
	if err != nil {
		return nil, ErrIO
	}
	fi, err := os.Stat(real)
	if err != nil {
		return nil, ErrIO
	}
	if !fi.IsDir() {
		return nil, ErrMissing
	}
	return &store{root: real}, nil
}

// linkParts splits a link's text into its parts. Any part that is not ".", ".." or a plain name
// refuses the link, and so does an absolute or empty text.
func linkParts(target string) ([]string, error) {
	parts := strings.Split(target, "/")
	for _, p := range parts {
		if !IsLinkPart(p) {
			return nil, ErrRefused
		}
	}
	return parts, nil
}

// locate walks names from the store folder, following links, and returns the real folder that
// holds the last entry, and that entry's name. Folders in the middle must exist and be folders.
//
// With follow set, a link at the last entry is followed too. The name comes back "" when what it
// leads to is the folder itself. Without follow, the last name is returned as it is, unlooked-at.
// With create set, folders named in names that do not exist are made; names from link text never are.
func (s *store) locate(names []string, create, follow bool) (dir, name string, err error) {
	dir = s.root
	queue := make([]step, len(names))
	for i, n := range names {
		queue[i] = step{name: n}
	}
	for len(queue) > 0 {
		cur := queue[0]
		queue = queue[1:]
		last := len(queue) == 0

		switch cur.name {
		case ".":
			if last {
				return dir, "", nil
			}
			continue
		case "..":
			if dir == s.root {
				return "", "", ErrRefused // would leave the store
			}
			dir = filepath.Dir(dir)
			if last {
				return dir, "", nil
			}
			continue
		}
		if last && !follow {
			return dir, cur.name, nil
		}

		full := filepath.Join(dir, cur.name)
		fi, err := os.Lstat(full)
		switch {
		case errors.Is(err, fs.ErrNotExist):
			if !create || cur.fromLink {
				return "", "", ErrMissing
			}
			if err := os.Mkdir(full, 0o755); err != nil {
				return "", "", ErrIO
			}
			dir = full
			continue
		case err != nil:
			return "", "", ErrIO
		}

		if fi.Mode()&fs.ModeSymlink != 0 {
			target, err := os.Readlink(full)
			if err != nil {
				return "", "", ErrIO
			}
			parts, err := linkParts(target)
			if err != nil {
				return "", "", err
			}
			s.follows++
			if s.follows > MaxLinks {
				return "", "", ErrRefused
			}
			next := make([]step, 0, len(parts)+len(queue))
			for _, p := range parts {
				next = append(next, step{name: p, fromLink: true})
			}
			queue = append(next, queue...)
			continue
		}

		if last {
			return dir, cur.name, nil
		}
		if !fi.IsDir() {
			return "", "", ErrMissing // something that is not a folder in the middle of a path
		}
		dir = full
	}
	return "", "", ErrMissing
}

// get returns the text of the document at names, following links.
func (s *store) get(names []string) (string, error) {
	dir, name, err := s.locate(names, false, true)
	if err != nil {
		return "", err
	}
	if name == "" {
		return "", ErrMissing
	}
	full := filepath.Join(dir, name)
	fi, err := os.Lstat(full)
	if errors.Is(err, fs.ErrNotExist) || (err == nil && fi.IsDir()) {
		return "", ErrMissing
	}
	if err != nil {
		return "", ErrIO
	}
	if !fi.Mode().IsRegular() {
		return "", ErrRefused
	}
	b, err := os.ReadFile(full)
	if err != nil {
		return "", ErrIO
	}
	return string(b), nil
}

// put saves text and a newline as the document at names, creating folders named in the path.
func (s *store) put(names []string, text string) error {
	dir, name, err := s.locate(names, true, false)
	if err != nil {
		return err
	}
	full := filepath.Join(dir, name)
	fi, err := os.Lstat(full)
	switch {
	case errors.Is(err, fs.ErrNotExist):
	case err != nil:
		return ErrIO
	case !fi.Mode().IsRegular():
		return ErrRefused // a link or a folder already has the name
	}
	f, err := os.OpenFile(full, os.O_WRONLY|os.O_CREATE|os.O_TRUNC|syscall.O_NOFOLLOW, 0o644)
	if err != nil {
		return ErrIO
	}
	_, werr := f.WriteString(text + "\n")
	cerr := f.Close()
	if werr != nil || cerr != nil {
		return ErrIO
	}
	return nil
}

// link makes names a symlink holding target. It creates no folders.
func (s *store) link(names []string, target string) error {
	dir, name, err := s.locate(names, false, false)
	if err != nil {
		return err
	}
	full := filepath.Join(dir, name)
	_, err = os.Lstat(full)
	switch {
	case err == nil:
		return ErrRefused
	case !errors.Is(err, fs.ErrNotExist):
		return ErrIO
	}
	if err := os.Symlink(target, full); err != nil {
		return ErrIO
	}
	return nil
}

// move renames whatever is at from to to. Links on the way to either are followed, but the last
// name of each is taken as it is. It creates no folders.
func (s *store) move(from, to []string) error {
	fdir, fname, err := s.locate(from, false, false)
	if err != nil {
		return err
	}
	src := filepath.Join(fdir, fname)
	fi, err := os.Lstat(src)
	if errors.Is(err, fs.ErrNotExist) {
		return ErrMissing
	}
	if err != nil {
		return ErrIO
	}

	tdir, tname, err := s.locate(to, false, false)
	if err != nil {
		return err
	}
	dst := filepath.Join(tdir, tname)
	_, err = os.Lstat(dst)
	switch {
	case err == nil:
		return ErrRefused
	case !errors.Is(err, fs.ErrNotExist):
		return ErrIO
	}
	if fi.IsDir() && (tdir == src || strings.HasPrefix(tdir, src+string(filepath.Separator))) {
		return ErrRefused // a folder moved into itself
	}
	if err := os.Rename(src, dst); err != nil {
		return ErrIO
	}
	return nil
}
