package main

import (
	"errors"
	"io/fs"
	"os"
	"strings"
	"syscall"
)

// Paths and links. A walk never lets the operating system follow a link by itself. It keeps
// the folders it has entered as a list of names from the store root, checks each one with
// Lstat, and expands each link's text part by part. So "..", the folder that really holds the
// current one (as cd -P does), is just a pop from that list, and nothing can leave the store.

const (
	maxPathNames = 8 // a path is 1 to 8 names
	maxLinks     = 8 // one command follows at most this many links
)

// store is the state of one command: the store root and how many links it has followed.
type store struct {
	root  string
	links int
}

// pending is a name still to be looked up. fromLink is set for names that came from a link's
// text; those are never created.
type pending struct {
	name     string
	fromLink bool
}

// found is where a walk ended.
type found struct {
	folder []string    // the folders from the root down to the one holding leaf
	leaf   string      // the last name; "" when the walk ended at a folder ("." or "..")
	info   fs.FileInfo // Lstat of leaf; nil when nothing is there
}

// parsePath splits a customer path into names, or refuses it.
func parsePath(s string) ([]DocName, error) {
	parts := strings.Split(s, "/")
	if len(parts) > maxPathNames {
		return nil, ErrRefused
	}
	names := make([]DocName, 0, len(parts))
	for _, p := range parts {
		n, err := NewDocName(p)
		if err != nil {
			return nil, err
		}
		names = append(names, n)
	}
	return names, nil
}

// dir is the physical path of a folder given as names from the root.
func (s *store) dir(folder []string) string {
	return strings.Join(append([]string{s.root}, folder...), "/")
}

// locate walks names from the store root. Every name but the last must lead to a folder.
// The last name is followed through links only when followLast is set. When create is set,
// folders named directly in the path that do not exist are made; names from link text never are.
func (s *store) locate(names []DocName, followLast, create bool) (found, error) {
	q := make([]pending, 0, len(names))
	for _, n := range names {
		q = append(q, pending{name: n.s})
	}
	var stack []string
	for len(q) > 0 {
		p := q[0]
		q = q[1:]
		last := len(q) == 0

		if p.name == "." || p.name == ".." {
			if p.name == ".." {
				if len(stack) == 0 {
					return found{}, ErrRefused // leaves the store
				}
				stack = stack[:len(stack)-1]
			}
			if last {
				return found{folder: stack}, nil
			}
			continue
		}

		path := s.dir(stack) + "/" + p.name
		info, err := os.Lstat(path)
		if err != nil {
			if !errors.Is(err, fs.ErrNotExist) {
				return found{}, ErrIO
			}
			if last {
				return found{folder: stack, leaf: p.name}, nil
			}
			if p.fromLink || !create {
				return found{}, ErrMissing
			}
			if err := os.Mkdir(path, 0o755); err != nil {
				return found{}, ErrIO
			}
			stack = append(stack, p.name)
			continue
		}

		if info.Mode()&fs.ModeSymlink != 0 && (!last || followLast) {
			s.links++
			if s.links > maxLinks {
				return found{}, ErrRefused
			}
			text, err := os.Readlink(path)
			if err != nil {
				return found{}, ErrIO
			}
			parts := strings.Split(text, "/")
			for _, part := range parts {
				if part != "." && part != ".." && !IsPlainName(part) {
					return found{}, ErrRefused
				}
			}
			next := make([]pending, 0, len(parts)+len(q))
			for _, part := range parts {
				next = append(next, pending{name: part, fromLink: true})
			}
			q = append(next, q...)
			continue
		}

		if info.IsDir() && !last {
			stack = append(stack, p.name)
			continue
		}
		if last {
			return found{folder: stack, leaf: p.name, info: info}, nil
		}
		// A file or a link that is not followed sits where a folder is needed.
		return found{}, ErrMissing
	}
	return found{folder: stack}, nil
}

// getDoc reads the document at path, following links.
func (s *store) getDoc(path string) (string, error) {
	names, err := parsePath(path)
	if err != nil {
		return "", err
	}
	f, err := s.locate(names, true, false)
	if err != nil {
		return "", err
	}
	if f.leaf == "" || f.info == nil || !f.info.Mode().IsRegular() {
		return "", ErrMissing
	}
	return ReadDoc(s.dir(f.folder), DocName{f.leaf})
}

// putDoc saves text as the document at path. Links and folders are never replaced.
func (s *store) putDoc(path, text string) error {
	names, err := parsePath(path)
	if err != nil {
		return err
	}
	f, err := s.locate(names, false, true)
	if err != nil {
		return err
	}
	if f.leaf == "" || (f.info != nil && !f.info.Mode().IsRegular()) {
		return ErrRefused
	}
	file, err := os.OpenFile(s.dir(f.folder)+"/"+f.leaf,
		os.O_WRONLY|os.O_CREATE|os.O_TRUNC|syscall.O_NOFOLLOW, 0o644)
	if err != nil {
		return ErrIO
	}
	_, werr := file.WriteString(text + "\n")
	cerr := file.Close()
	if werr != nil || cerr != nil {
		return ErrIO
	}
	return nil
}

// linkPath makes path a symlink holding target.
func (s *store) linkPath(path, target string) error {
	names, err := parsePath(path)
	if err != nil {
		return err
	}
	if target == "" || strings.HasPrefix(target, "/") {
		return ErrRefused
	}
	f, err := s.locate(names, false, false)
	if err != nil {
		return err
	}
	if f.leaf == "" || f.info != nil {
		return ErrRefused
	}
	if err := os.Symlink(target, s.dir(f.folder)+"/"+f.leaf); err != nil {
		return ErrIO
	}
	return nil
}

// movePath renames a document, a link or a folder. Links on the way are followed; the last
// name of each path is taken as it is.
func (s *store) movePath(from, to string) error {
	fromNames, err := parsePath(from)
	if err != nil {
		return err
	}
	toNames, err := parsePath(to)
	if err != nil {
		return err
	}
	f, err := s.locate(fromNames, false, false)
	if err != nil {
		return err
	}
	if f.leaf == "" || f.info == nil {
		return ErrMissing
	}
	t, err := s.locate(toNames, false, false)
	if err != nil {
		return err
	}
	if t.leaf == "" || t.info != nil {
		return ErrRefused
	}
	if f.info.IsDir() && within(t.folder, f.folder, f.leaf) {
		return ErrRefused // a folder moved into itself
	}
	if err := os.Rename(s.dir(f.folder)+"/"+f.leaf, s.dir(t.folder)+"/"+t.leaf); err != nil {
		return ErrIO
	}
	return nil
}

// within reports whether folder lies inside the folder parent/child.
func within(folder, parent []string, child string) bool {
	if len(folder) < len(parent)+1 || folder[len(parent)] != child {
		return false
	}
	for i := range parent {
		if folder[i] != parent[i] {
			return false
		}
	}
	return true
}
