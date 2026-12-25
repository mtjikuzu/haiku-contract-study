package main

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
)

const (
	maxNames   = 8 // names in one path from a customer
	maxFollows = 8 // links one command may follow
)

// kind is what a walk found at the end of a path.
type kind int

const (
	kMissing kind = iota
	kDir
	kFile
	kLink
	kOther // a device, pipe or socket: never read or written
)

// part is one name waiting to be looked at during a walk.
type part struct {
	name     string
	fromLink bool // came from a link's text, so it is never made
}

// place is where a walk ended. The entry is name inside dir, which is a real folder
// (no links) counted from the store root. name is "" when the walk ended at dir itself.
type place struct {
	dir  []string
	name string
	kind kind
}

// walker looks up paths in one store. One walker serves one command, so its link
// count covers the whole command.
type walker struct {
	root    string
	follows int
}

// userPath splits a path from a customer into names, or refuses it.
func userPath(s string) ([]part, error) {
	names := strings.Split(s, "/")
	if len(names) > maxNames {
		return nil, ErrRefused
	}
	parts := make([]part, 0, len(names))
	for _, n := range names {
		if _, err := NewDocName(n); err != nil {
			return nil, ErrRefused
		}
		parts = append(parts, part{name: n})
	}
	return parts, nil
}

// abs is the operating-system path of name inside dir (or of dir itself when name is "").
func (w *walker) abs(dir []string, name string) string {
	elems := append([]string{w.root}, dir...)
	if name != "" {
		elems = append(elems, name)
	}
	return filepath.Join(elems...)
}

// walk looks up queue from the store root, one part at a time. A part that is not the
// last is a folder: a link there is followed, and a missing folder is made when create
// is set, unless the part came from a link's text. The last part is an entry: a link
// there is followed only when followLast is set.
func (w *walker) walk(queue []part, create, followLast bool) (place, error) {
	var cur []string
	for len(queue) > 0 {
		p := queue[0]
		queue = queue[1:]
		last := len(queue) == 0

		if p.name == "." || p.name == ".." {
			if p.name == ".." {
				if len(cur) == 0 {
					return place{}, ErrRefused // would leave the store
				}
				cur = append([]string(nil), cur[:len(cur)-1]...)
			}
			if last {
				return place{dir: cur, kind: kDir}, nil
			}
			continue
		}

		st, err := os.Lstat(w.abs(cur, p.name))
		if err != nil && !errors.Is(err, fs.ErrNotExist) {
			return place{}, ErrIO
		}
		k := kMissing
		switch {
		case err != nil:
		case st.Mode()&fs.ModeSymlink != 0:
			k = kLink
		case st.IsDir():
			k = kDir
		case st.Mode().IsRegular():
			k = kFile
		default:
			k = kOther
		}

		if k == kLink && (!last || followLast) {
			if err := w.follow(&queue, cur, p.name); err != nil {
				return place{}, err
			}
			continue
		}
		if last {
			return place{dir: cur, name: p.name, kind: k}, nil
		}
		switch k {
		case kDir:
			cur = push(cur, p.name)
		case kMissing:
			if !create || p.fromLink {
				return place{}, ErrMissing
			}
			if err := os.Mkdir(w.abs(cur, p.name), 0o755); err != nil {
				return place{}, ErrIO
			}
			cur = push(cur, p.name)
		default: // a file or device in the middle of a path
			return place{}, ErrMissing
		}
	}
	return place{dir: cur, kind: kDir}, nil
}

// follow puts the parts of the link at name inside cur at the front of the queue.
// The link's folder stays cur, so ".." means the real parent, as with cd -P.
func (w *walker) follow(queue *[]part, cur []string, name string) error {
	w.follows++
	if w.follows > maxFollows {
		return ErrRefused
	}
	text, err := os.Readlink(w.abs(cur, name))
	if err != nil {
		return ErrIO
	}
	var parts []part
	for _, s := range strings.Split(text, "/") {
		if s != "." && s != ".." {
			if _, err := NewDocName(s); err != nil {
				return ErrRefused
			}
		}
		parts = append(parts, part{name: s, fromLink: true})
	}
	*queue = append(parts, *queue...)
	return nil
}

// push returns a new folder path: dir with name added at the end.
func push(dir []string, name string) []string {
	out := make([]string, len(dir)+1)
	copy(out, dir)
	out[len(dir)] = name
	return out
}

// within reports whether folder path p is prefix or lies inside it.
func within(p, prefix []string) bool {
	if len(prefix) > len(p) {
		return false
	}
	for i := range prefix {
		if p[i] != prefix[i] {
			return false
		}
	}
	return true
}
