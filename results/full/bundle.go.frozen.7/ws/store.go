package main

import (
	"errors"
	"io/fs"
	"os"
	"strings"
)

// Limits from the store's rules.
const (
	maxNames = 8 // names in one customer path
	maxLinks = 8 // symlinks one command may follow
)

// A place in the store is named by its stack: the names from the store root down to it, with
// no symlinks among them. Every walk goes name by name with Lstat, so a stack is always real
// folders, and ".." pops it, which is what cd -P does.

type kind int

const (
	kMissing kind = iota // nothing there
	kDir
	kFile
	kOther // a pipe, socket or device: never opened
)

// node is what a name leads to. stack is its place in the store, for kDir and kFile.
type node struct {
	kind  kind
	stack []string
}

// parsePath splits a customer path into its names, or refuses it.
func parsePath(s string) ([]string, error) {
	names := strings.Split(s, "/")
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

// walker resolves paths in the store at root. Make one per command, so the link count covers
// the whole command.
type walker struct {
	root  string
	links int
}

// full is the operating system path of the place at stack.
func (w *walker) full(stack []string) string {
	return strings.Join(append([]string{w.root}, stack...), "/")
}

// child is stack with name added at the end. It never shares memory with stack.
func child(stack []string, name string) []string {
	out := make([]string, len(stack)+1)
	copy(out, stack)
	out[len(stack)] = name
	return out
}

// entry looks at the name directly inside the folder at stack. A symlink is followed. A name
// that is not there is kMissing, and a link that leads to nothing is ErrMissing.
func (w *walker) entry(stack []string, name string) (node, error) {
	here := child(stack, name)
	st, err := os.Lstat(w.full(here))
	if errors.Is(err, fs.ErrNotExist) {
		return node{kind: kMissing}, nil
	}
	if err != nil {
		return node{}, ErrIO
	}
	switch {
	case st.Mode()&os.ModeSymlink != 0:
		return w.follow(stack, name)
	case st.IsDir():
		return node{kind: kDir, stack: here}, nil
	case st.Mode().IsRegular():
		return node{kind: kFile, stack: here}, nil
	default:
		return node{kind: kOther, stack: here}, nil
	}
}

// follow reads the link called name in the folder at stack, and walks its text from that folder.
func (w *walker) follow(stack []string, name string) (node, error) {
	if w.links == maxLinks {
		return node{}, ErrRefused
	}
	w.links++
	text, err := os.Readlink(w.full(child(stack, name)))
	if err != nil {
		return node{}, ErrIO
	}
	parts := strings.Split(text, "/")
	for _, p := range parts {
		if p != "." && p != ".." && !IsPlainName(p) {
			return node{}, ErrRefused
		}
	}
	n, err := w.walk(stack, parts)
	if err != nil {
		return node{}, err
	}
	if n.kind == kMissing {
		return node{}, ErrMissing
	}
	return n, nil
}

// walk goes through names one after another, starting in the folder at stack. Every name but
// the last must lead to a folder, or the walk is ErrMissing. The result is what the last name
// leads to. Names may be "." or "..", as link text can use them.
func (w *walker) walk(stack []string, names []string) (node, error) {
	cur := stack
	last := node{kind: kDir, stack: cur}
	for i, name := range names {
		switch name {
		case ".":
			last = node{kind: kDir, stack: cur}
		case "..":
			if len(cur) == 0 {
				return node{}, ErrRefused // would leave the store
			}
			cur = cur[:len(cur)-1]
			last = node{kind: kDir, stack: cur}
		default:
			n, err := w.entry(cur, name)
			if err != nil {
				return node{}, err
			}
			last = n
		}
		if i < len(names)-1 {
			if last.kind != kDir {
				return node{}, ErrMissing
			}
			cur = last.stack
		}
	}
	return last, nil
}

// folderOf walks the folders above the last of names, which must all exist. It returns the
// folder's stack.
func (w *walker) folderOf(names []string) ([]string, error) {
	n, err := w.walk(nil, names[:len(names)-1])
	if err != nil {
		return nil, err
	}
	if n.kind != kDir {
		return nil, ErrMissing
	}
	return n.stack, nil
}

// makeFolders walks the folders above the last of names, as put does. It stops at the first
// folder that does not exist. It returns the folder reached, and the names still to be made.
// Links are followed, and a link that leads to nothing is ErrMissing.
func (w *walker) makeFolders(names []string) ([]string, []string, error) {
	var cur []string
	for i, name := range names[:len(names)-1] {
		n, err := w.entry(cur, name)
		if err != nil {
			return nil, nil, err
		}
		if n.kind == kMissing {
			return cur, names[i : len(names)-1], nil
		}
		if n.kind != kDir {
			return nil, nil, ErrMissing
		}
		cur = n.stack
	}
	return cur, nil, nil
}

// within reports whether the place at dir is the place at of, or inside it.
func within(dir, of []string) bool {
	if len(dir) < len(of) {
		return false
	}
	for i := range of {
		if dir[i] != of[i] {
			return false
		}
	}
	return true
}
