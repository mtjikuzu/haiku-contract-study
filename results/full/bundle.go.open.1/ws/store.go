package main

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
)

// The store: every operation walks a path from the store folder one real folder at a time.
// Symlinks are followed by splitting their text into parts, so the walk never touches a symlink
// itself, and it never leaves the store: ".." at the store folder is refused.

// maxLinks is how many symlinks one command may follow.
const maxLinks = 8

// comp is one step of a walk.
type comp struct {
	name string
	user bool // typed by the customer (so may be created by put); false for parts of link text
	leaf bool // the last entry of the path
}

// walker is made for one command, so the link count covers the whole command.
type walker struct {
	root  string // real absolute path of the store folder
	links int    // symlinks followed so far
}

func newWalker(root string) (*walker, error) {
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
	st, err := os.Stat(real)
	if err != nil {
		return nil, ErrIO
	}
	if !st.IsDir() {
		return nil, ErrMissing
	}
	return &walker{root: real}, nil
}

// userPath turns a customer path into walk steps. The last name is the leaf.
func userPath(s string) ([]comp, error) {
	names, err := SplitPath(s)
	if err != nil {
		return nil, err
	}
	comps := make([]comp, len(names))
	for i, n := range names {
		comps[i] = comp{name: n, user: true, leaf: i == len(names)-1}
	}
	return comps, nil
}

// walk goes from the folder cur through queue. Every step except a leaf must be a folder, and links
// are followed (and their parts walked) on the way. It returns the real folder that holds the leaf
// and the leaf's name. With followLeaf false the leaf is returned as it is, without being looked at.
// A name of "" means the leaf is a folder itself, which only happens when followLeaf is true.
// With create true, missing folders typed by the customer are made.
func (w *walker) walk(cur string, queue []comp, followLeaf, create bool) (string, string, error) {
	for len(queue) > 0 {
		c := queue[0]
		queue = queue[1:]
		if c.name == "." || c.name == ".." {
			if c.name == ".." {
				if cur == w.root {
					return "", "", ErrRefused
				}
				cur = filepath.Dir(cur) // cur is always real, so this is cd -P ..
			}
			if c.leaf {
				return cur, "", nil
			}
			continue
		}
		if c.leaf && !followLeaf {
			return cur, c.name, nil
		}
		p := filepath.Join(cur, c.name)
		st, err := os.Lstat(p)
		if errors.Is(err, fs.ErrNotExist) {
			if c.user && create && !c.leaf {
				if err := os.Mkdir(p, 0o755); err != nil {
					return "", "", ErrIO
				}
				cur = p
				continue
			}
			return "", "", ErrMissing
		}
		if err != nil {
			return "", "", ErrIO
		}
		switch {
		case st.IsDir():
			cur = p
			if c.leaf {
				return cur, "", nil
			}
		case st.Mode()&fs.ModeSymlink != 0:
			w.links++
			if w.links > maxLinks {
				return "", "", ErrRefused
			}
			text, err := os.Readlink(p)
			if err != nil {
				return "", "", ErrIO
			}
			parts, err := LinkParts(text)
			if err != nil {
				return "", "", err
			}
			next := make([]comp, 0, len(parts)+len(queue))
			for i, part := range parts {
				next = append(next, comp{name: part, leaf: c.leaf && i == len(parts)-1})
			}
			queue = append(next, queue...)
		case c.leaf && st.Mode().IsRegular():
			return cur, c.name, nil
		default:
			// Not a folder in the middle of a path, or not a document at the end (devices, pipes, ...).
			return "", "", ErrMissing
		}
	}
	return cur, "", nil
}

// locate walks all of a customer path, returning the folder holding the leaf and the leaf's name.
func (w *walker) locate(path string, followLeaf, create bool) (string, string, error) {
	comps, err := userPath(path)
	if err != nil {
		return "", "", err
	}
	return w.walk(w.root, comps, followLeaf, create)
}

// GetDoc returns the text of the document at path, with links followed.
func GetDoc(root, path string) (string, error) {
	w, err := newWalker(root)
	if err != nil {
		return "", err
	}
	dir, name, err := w.locate(path, true, false)
	if err != nil {
		return "", err
	}
	if name == "" {
		return "", ErrMissing // a folder
	}
	p := filepath.Join(dir, name)
	st, err := os.Lstat(p)
	if errors.Is(err, fs.ErrNotExist) {
		return "", ErrMissing
	}
	if err != nil {
		return "", ErrIO
	}
	if !st.Mode().IsRegular() {
		return "", ErrMissing
	}
	b, err := os.ReadFile(p)
	if err != nil {
		return "", ErrIO
	}
	return string(b), nil
}

// PutDoc saves text and a newline as the document at path, creating folders named in path.
func PutDoc(root, path, text string) error {
	w, err := newWalker(root)
	if err != nil {
		return err
	}
	dir, name, err := w.locate(path, false, true)
	if err != nil {
		return err
	}
	if name == "" {
		return ErrRefused
	}
	p := filepath.Join(dir, name)
	st, err := os.Lstat(p)
	if err == nil && !st.Mode().IsRegular() {
		return ErrRefused // a link or a folder already has the name
	}
	if err != nil && !errors.Is(err, fs.ErrNotExist) {
		return ErrIO
	}
	return writeFile(dir, p, text+"\n")
}

// writeFile replaces p with data through a temporary file in dir, so a reader never sees half of it.
func writeFile(dir, p, data string) error {
	tmp, err := os.CreateTemp(dir, ".put-*")
	if err != nil {
		return ErrIO
	}
	_, werr := tmp.WriteString(data)
	cerr := tmp.Close()
	fail := func() error {
		os.Remove(tmp.Name())
		return ErrIO
	}
	if werr != nil || cerr != nil {
		return fail()
	}
	if err := os.Chmod(tmp.Name(), 0o644); err != nil {
		return fail()
	}
	if err := os.Rename(tmp.Name(), p); err != nil {
		return fail()
	}
	return nil
}

// LinkDoc makes path a symlink whose text is target. Nothing is created but the link itself.
func LinkDoc(root, path, target string) error {
	if _, err := SplitPath(path); err != nil {
		return err
	}
	if target == "" || strings.HasPrefix(target, "/") {
		return ErrRefused
	}
	w, err := newWalker(root)
	if err != nil {
		return err
	}
	dir, name, err := w.locate(path, false, false)
	if err != nil {
		return err
	}
	if name == "" {
		return ErrRefused
	}
	p := filepath.Join(dir, name)
	_, err = os.Lstat(p)
	if err == nil {
		return ErrRefused // already taken
	}
	if !errors.Is(err, fs.ErrNotExist) {
		return ErrIO
	}
	if err := os.Symlink(target, p); err != nil {
		return ErrIO
	}
	return nil
}

// MoveDoc renames whatever is at from (a document, a link or a folder) to to.
func MoveDoc(root, from, to string) error {
	fromComps, err := userPath(from)
	if err != nil {
		return err
	}
	toComps, err := userPath(to)
	if err != nil {
		return err
	}
	w, err := newWalker(root)
	if err != nil {
		return err
	}
	fdir, fname, err := w.walk(w.root, fromComps, false, false)
	if err != nil {
		return err
	}
	if fname == "" {
		return ErrRefused
	}
	fp := filepath.Join(fdir, fname)
	fst, err := os.Lstat(fp)
	if errors.Is(err, fs.ErrNotExist) {
		return ErrMissing
	}
	if err != nil {
		return ErrIO
	}
	tdir, tname, err := w.walk(w.root, toComps, false, false)
	if err != nil {
		return err
	}
	if tname == "" {
		return ErrRefused
	}
	tp := filepath.Join(tdir, tname)
	_, err = os.Lstat(tp)
	if err == nil {
		return ErrRefused // something is already at to
	}
	if !errors.Is(err, fs.ErrNotExist) {
		return ErrIO
	}
	if fst.IsDir() && (tdir == fp || strings.HasPrefix(tdir, fp+"/")) {
		return ErrRefused // a folder into itself
	}
	if err := os.Rename(fp, tp); err != nil {
		return ErrIO
	}
	return nil
}
