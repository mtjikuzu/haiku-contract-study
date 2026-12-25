package main

import (
	"errors"
	"io/fs"
	"os"
	"slices"
	"strings"
)

// The most names a path may have, and the most links one command may follow.
const (
	maxNames = 8
	maxLinks = 8
)

// ParsePath splits a path from a customer into its names. A path that breaks the naming rules is refused.
func ParsePath(raw string) ([]string, error) {
	names := strings.Split(raw, "/")
	if len(names) > maxNames {
		return nil, ErrRefused
	}
	for _, n := range names {
		if !IsPlainName(n) {
			return nil, ErrRefused
		}
	}
	return names, nil
}

// linkParts checks the text of a link when it is used. The text must be relative, and each part
// must be ".", ".." or a plain name.
func linkParts(text string) ([]string, error) {
	if text == "" || strings.HasPrefix(text, "/") {
		return nil, ErrRefused
	}
	parts := strings.Split(text, "/")
	for _, p := range parts {
		if p != "." && p != ".." && !IsPlainName(p) {
			return nil, ErrRefused
		}
	}
	return parts, nil
}

// walk is one command's view of the store. Its folder is always a list of names from the store
// root, and every name in that list is a real folder, never a link. So ".." is the folder that
// really holds the current one, and it can never climb above the store root.
type walk struct {
	root  string
	links int // links followed so far by this command
}

// item is a name still to be walked. user is false for names that came from a link's text.
type item struct {
	name string
	user bool
}

// place is where a walk ended: the entry name inside the folder dir. An empty name means dir itself.
// pending lists caller folders that do not exist yet; only a walk that may create folders sets it.
type place struct {
	dir     []string
	name    string
	pending []string
}

// abs is the real path of name inside dir. An empty name gives the path of dir itself.
func (w *walk) abs(dir []string, name string) string {
	parts := append([]string{w.root}, dir...)
	if name != "" {
		parts = append(parts, name)
	}
	return strings.Join(parts, "/")
}

// resolve walks names from the store root. Links among them are followed. Every name but the last
// must end up a folder. The last name is followed as well when followLast is set (get); otherwise it
// is returned as it is (put, link, move). When create is set, caller folders that do not exist are
// returned in pending instead of being an error, and the last name is then a new entry.
func (w *walk) resolve(names []string, followLast, create bool) (place, error) {
	queue := make([]item, 0, len(names))
	for _, n := range names {
		queue = append(queue, item{n, true})
	}
	var dir []string
	for len(queue) > 0 {
		it := queue[0]
		queue = queue[1:]
		last := len(queue) == 0
		switch it.name {
		case ".":
			if last {
				return place{dir: dir}, nil
			}
			continue
		case "..":
			if len(dir) == 0 {
				return place{}, ErrRefused // would leave the store
			}
			dir = slices.Clone(dir[:len(dir)-1])
			if last {
				return place{dir: dir}, nil
			}
			continue
		}
		if last && !followLast {
			return place{dir: dir, name: it.name}, nil
		}

		st, err := os.Lstat(w.abs(dir, it.name))
		if errors.Is(err, fs.ErrNotExist) {
			if last {
				return place{dir: dir, name: it.name}, nil
			}
			if it.user && create {
				// Every name left in the queue is a caller name, since link text is always
				// consumed before the caller's own names. None of them can exist yet.
				pending := []string{it.name}
				for len(queue) > 1 {
					pending = append(pending, queue[0].name)
					queue = queue[1:]
				}
				return place{dir: dir, name: queue[0].name, pending: pending}, nil
			}
			return place{}, ErrMissing
		}
		if err != nil {
			return place{}, ErrIO
		}

		switch {
		case st.Mode()&fs.ModeSymlink != 0:
			text, err := os.Readlink(w.abs(dir, it.name))
			if err != nil {
				return place{}, ErrIO
			}
			w.links++
			if w.links > maxLinks {
				return place{}, ErrRefused
			}
			parts, err := linkParts(text)
			if err != nil {
				return place{}, err
			}
			next := make([]item, 0, len(parts)+len(queue))
			for _, p := range parts {
				next = append(next, item{p, false})
			}
			queue = append(next, queue...)
		case st.IsDir():
			if last {
				return place{dir: dir, name: it.name}, nil
			}
			dir = append(slices.Clone(dir), it.name)
		default:
			if last {
				return place{dir: dir, name: it.name}, nil
			}
			return place{}, ErrMissing // not a folder in the middle of a path
		}
	}
	return place{dir: dir}, nil
}
