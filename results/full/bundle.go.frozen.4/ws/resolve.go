package main

import (
	"errors"
	"os"
	"path/filepath"
	"strings"
)

// maxLinks is how many symbolic links one command may follow.
const maxLinks = 8

// splitPath checks a customer's path: 1 to 8 plain names joined by '/'.
func splitPath(raw string) ([]string, error) {
	names := strings.Split(raw, "/")
	if len(names) > 8 {
		return nil, ErrRefused
	}
	for _, n := range names {
		if !IsPlainName(n) {
			return nil, ErrRefused
		}
	}
	return names, nil
}

// item is one name still to be looked at. user is true for names from the customer's path.
// last is true for the final name of the thing being looked at.
type item struct {
	name string
	user bool
	last bool
}

// userItems turns the names of a checked path into items.
func userItems(names []string) []item {
	items := make([]item, len(names))
	for i, n := range names {
		items[i] = item{name: n, user: true, last: i == len(names)-1}
	}
	return items
}

// walker moves through the store one name at a time, physically, as `cd -P` does.
// stack holds the folders from the store root down to where it is now, so it can
// never leave the store: `..` at the root is refused.
type walker struct {
	root   string
	stack  []string
	links  int
	create bool // make missing folders that the customer named (put)
	follow bool // follow the final name when it is a link (get)
}

// dir is the physical path of the folder the walker is in.
func (w *walker) dir() string {
	return filepath.Join(append([]string{w.root}, w.stack...)...)
}

// walk looks at the items in order, following links on the way. Every name but the last
// must be a folder. It returns the name of the final entry, which is in dir(). The name is
// "" when the final entry is a folder itself, and then dir() is that folder.
// When follow is false the final name is returned without being looked at.
func (w *walker) walk(queue []item) (string, error) {
	for len(queue) > 0 {
		it := queue[0]
		queue = queue[1:]

		if it.name == "." || it.name == ".." {
			if it.name == ".." {
				if len(w.stack) == 0 {
					return "", ErrRefused // would leave the store
				}
				w.stack = w.stack[:len(w.stack)-1]
			}
			if it.last {
				return "", nil
			}
			continue
		}
		if it.last && !w.follow {
			return it.name, nil
		}

		p := filepath.Join(w.dir(), it.name)
		fi, err := os.Lstat(p)
		if errors.Is(err, os.ErrNotExist) {
			if it.last {
				return "", ErrMissing
			}
			if it.user && w.create {
				if err := os.Mkdir(p, 0o755); err != nil {
					return "", ErrIO
				}
				w.stack = append(w.stack, it.name)
				continue
			}
			return "", ErrMissing
		}
		if err != nil {
			return "", ErrIO
		}

		switch {
		case fi.Mode()&os.ModeSymlink != 0:
			w.links++
			if w.links > maxLinks {
				return "", ErrRefused
			}
			target, err := os.Readlink(p)
			if err != nil {
				return "", ErrIO
			}
			// Each part must be ".", ".." or a plain name. An absolute target starts
			// with an empty part, so it is refused here too.
			parts := strings.Split(target, "/")
			for _, s := range parts {
				if s != "." && s != ".." && !IsPlainName(s) {
					return "", ErrRefused
				}
			}
			// The target is relative to the folder the link is in, which is dir() now.
			items := make([]item, 0, len(parts)+len(queue))
			for i, s := range parts {
				items = append(items, item{name: s, last: it.last && i == len(parts)-1})
			}
			queue = append(items, queue...)
		case fi.IsDir():
			w.stack = append(w.stack, it.name)
			if it.last {
				return "", nil
			}
		case it.last && fi.Mode().IsRegular():
			return it.name, nil
		case it.last:
			return "", ErrRefused // not a file or folder: a device or pipe
		default:
			return "", ErrMissing // not a folder in the middle of a path
		}
	}
	return "", nil
}
