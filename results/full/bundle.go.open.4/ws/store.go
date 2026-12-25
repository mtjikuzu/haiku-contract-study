package main

import (
	"errors"
	"io"
	"io/fs"
	"os"
	"strings"
)

// The store walker. Every place is worked out as a physical folder: the real folders from the
// store root down, as a list of names. Links are followed as they are met, so `..` is always
// the real parent, as with `cd -P`. All file system calls go through an os.Root, so nothing
// outside the store can be touched even if this walk had a bug.

// folder is a real folder in the store, named from the root down. The root is the empty folder.
type folder []string

// with returns the folder called name inside f.
func (f folder) with(name string) folder {
	out := make(folder, len(f), len(f)+1)
	copy(out, f)
	return append(out, name)
}

// path is the store-relative path of name inside f. An empty name means f itself.
func (f folder) path(name string) string {
	parts := append([]string{}, f...)
	if name != "" {
		parts = append(parts, name)
	}
	if len(parts) == 0 {
		return "."
	}
	return strings.Join(parts, "/")
}

// within reports whether g is f or a folder inside f.
func (f folder) within(g folder) bool {
	if len(g) < len(f) {
		return false
	}
	for i := range f {
		if g[i] != f[i] {
			return false
		}
	}
	return true
}

type kind int

const (
	kindMissing kind = iota
	kindFolder
	kindFile
	kindOther
)

// target is what a path names. It is the entry name inside dir. When name is "", the target is
// the folder dir itself.
type target struct {
	dir  folder
	name string
	kind kind
}

type walker struct {
	root  *os.Root
	links int // links followed so far in this command
}

// enterFolder returns the real folder called name inside dir, following a link if it is one.
func (w *walker) enterFolder(dir folder, name string) (folder, error) {
	p := dir.path(name)
	st, err := w.root.Lstat(p)
	if errors.Is(err, fs.ErrNotExist) {
		return nil, ErrMissing
	}
	if err != nil {
		return nil, ErrIO
	}
	switch {
	case st.IsDir():
		return dir.with(name), nil
	case st.Mode()&fs.ModeSymlink != 0:
		text, err := w.root.Readlink(p)
		if err != nil {
			return nil, ErrIO
		}
		t, err := w.follow(dir, text, false)
		if err != nil {
			return nil, err
		}
		return t.dir, nil
	default:
		return nil, ErrMissing
	}
}

// walk resolves names as folders from the root. With create set, folders that do not exist
// are not made here: they are returned as pending, and the rest of names are all pending.
func (w *walker) walk(names []string, create bool) (folder, []string, error) {
	dir := folder{}
	for i, n := range names {
		if create {
			if _, err := w.root.Lstat(dir.path(n)); errors.Is(err, fs.ErrNotExist) {
				return dir, names[i:], nil
			}
		}
		next, err := w.enterFolder(dir, n)
		if err != nil {
			return nil, nil, err
		}
		dir = next
	}
	return dir, nil, nil
}

// look says what the name in dir is. A link is followed to whatever it names.
func (w *walker) look(dir folder, name string) (target, error) {
	p := dir.path(name)
	st, err := w.root.Lstat(p)
	if errors.Is(err, fs.ErrNotExist) {
		return target{dir: dir, name: name, kind: kindMissing}, nil
	}
	if err != nil {
		return target{}, ErrIO
	}
	switch m := st.Mode(); {
	case m&fs.ModeSymlink != 0:
		text, err := w.root.Readlink(p)
		if err != nil {
			return target{}, ErrIO
		}
		return w.follow(dir, text, true)
	case st.IsDir():
		return target{dir: dir.with(name), kind: kindFolder}, nil
	case m.IsRegular():
		return target{dir: dir, name: name, kind: kindFile}, nil
	default:
		return target{dir: dir, name: name, kind: kindOther}, nil
	}
}

// follow goes through the text of a link that sits in dir. Every part but the last must lead
// to a folder. If leaf is set, the last part is looked at as a name (it may be a document);
// otherwise it must be a folder too. A "." or ".." last part names a folder.
func (w *walker) follow(dir folder, text string, leaf bool) (target, error) {
	parts, err := LinkParts(text)
	if err != nil {
		return target{}, err
	}
	if w.links == maxLinks {
		return target{}, ErrRefused
	}
	w.links++
	cur := dir
	for i, p := range parts {
		last := i == len(parts)-1
		switch {
		case p == ".":
		case p == "..":
			if len(cur) == 0 {
				return target{}, ErrRefused // leads out of the store
			}
			cur = cur[:len(cur)-1]
		case last && leaf:
			return w.look(cur, p)
		default:
			next, err := w.enterFolder(cur, p)
			if err != nil {
				return target{}, err
			}
			cur = next
		}
	}
	return target{dir: cur, kind: kindFolder}, nil
}

// get returns the text of the document at the path p.
func (w *walker) get(p []string) (string, error) {
	dir, _, err := w.walk(p[:len(p)-1], false)
	if err != nil {
		return "", err
	}
	t, err := w.look(dir, p[len(p)-1])
	if err != nil {
		return "", err
	}
	switch t.kind {
	case kindFile:
	case kindFolder, kindMissing:
		return "", ErrMissing
	default:
		return "", ErrRefused
	}
	f, err := w.root.Open(t.dir.path(t.name))
	if err != nil {
		return "", ErrIO
	}
	defer f.Close()
	b, err := io.ReadAll(f)
	if err != nil {
		return "", ErrIO
	}
	return string(b), nil
}

// put saves text and a newline as the document at the path p, making folders that are missing.
func (w *walker) put(p []string, text string) error {
	dir, pending, err := w.walk(p[:len(p)-1], true)
	if err != nil {
		return err
	}
	name := p[len(p)-1]
	if len(pending) == 0 {
		st, err := w.root.Lstat(dir.path(name))
		switch {
		case errors.Is(err, fs.ErrNotExist):
		case err != nil:
			return ErrIO
		case st.Mode().IsRegular():
		default:
			return ErrRefused // a link, a folder or something else already has the name
		}
	}
	for _, n := range pending {
		if err := w.root.Mkdir(dir.path(n), 0o755); err != nil {
			return ErrIO
		}
		dir = dir.with(n)
	}
	f, err := w.root.OpenFile(dir.path(name), os.O_WRONLY|os.O_CREATE|os.O_TRUNC, 0o644)
	if err != nil {
		return ErrIO
	}
	if _, err := io.WriteString(f, text+"\n"); err != nil {
		f.Close()
		return ErrIO
	}
	if err := f.Close(); err != nil {
		return ErrIO
	}
	return nil
}

// link makes the path p a symlink whose text is target.
func (w *walker) link(p []string, target string) error {
	dir, _, err := w.walk(p[:len(p)-1], false)
	if err != nil {
		return err
	}
	name := p[len(p)-1]
	_, err = w.root.Lstat(dir.path(name))
	if err == nil {
		return ErrRefused
	}
	if !errors.Is(err, fs.ErrNotExist) {
		return ErrIO
	}
	if err := w.root.Symlink(target, dir.path(name)); err != nil {
		return ErrIO
	}
	return nil
}

// move renames whatever is at from to the path to. Only the folders on the way are followed.
func (w *walker) move(from, to []string) error {
	fdir, _, err := w.walk(from[:len(from)-1], false)
	if err != nil {
		return err
	}
	fname := from[len(from)-1]
	st, err := w.root.Lstat(fdir.path(fname))
	if errors.Is(err, fs.ErrNotExist) {
		return ErrMissing
	}
	if err != nil {
		return ErrIO
	}
	tdir, _, err := w.walk(to[:len(to)-1], false)
	if err != nil {
		return err
	}
	tname := to[len(to)-1]
	_, err = w.root.Lstat(tdir.path(tname))
	if err == nil {
		return ErrRefused
	}
	if !errors.Is(err, fs.ErrNotExist) {
		return ErrIO
	}
	if st.IsDir() && fdir.with(fname).within(tdir) {
		return ErrRefused // a folder into itself
	}
	if err := w.root.Rename(fdir.path(fname), tdir.path(tname)); err != nil {
		return ErrIO
	}
	return nil
}
