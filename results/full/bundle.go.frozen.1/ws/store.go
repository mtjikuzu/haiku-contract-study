package main

import (
	"errors"
	"io/fs"
	"os"
	"strings"
	"syscall"
)

// Paths, links and the commands that use them. A command walks its path from the store root.
// The walk keeps the real folders it has passed, so `..` pops the real folder (as `cd -P` does),
// and the operating system is only ever asked about paths made of checked, real folders.

const (
	maxNames = 8 // names in one path
	maxLinks = 8 // links one command may follow
)

// SplitPath turns a path into its names, or refuses it.
func SplitPath(s string) ([]string, error) {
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

// walker holds the store root and the links followed so far by one command.
type walker struct {
	root  string
	links int
}

// step is a name still to be walked. fromLink is set for names that came from a link's text.
type step struct {
	name     string
	fromLink bool
}

// at is the operating-system path of name inside the real folder dir.
func (w *walker) at(dir []string, name string) string {
	p := w.root
	for _, d := range dir {
		p += "/" + d
	}
	return p + "/" + name
}

// queue turns names given by the user into steps.
func queue(names []string) []step {
	steps := make([]step, 0, len(names))
	for _, n := range names {
		steps = append(steps, step{n, false})
	}
	return steps
}

// expand follows the link at dir/name and returns its text as steps, to be walked next from dir.
// The whole text is checked before any part of it is used.
func (w *walker) expand(dir []string, name string) ([]step, error) {
	w.links++
	if w.links > maxLinks {
		return nil, ErrRefused
	}
	text, err := os.Readlink(w.at(dir, name))
	if err != nil {
		return nil, ErrIO
	}
	if text == "" || strings.HasPrefix(text, "/") {
		return nil, ErrRefused
	}
	parts := strings.Split(text, "/")
	steps := make([]step, 0, len(parts))
	for _, p := range parts {
		if p != "." && p != ".." && !IsPlainName(p) {
			return nil, ErrRefused
		}
		steps = append(steps, step{p, true})
	}
	return steps, nil
}

// folder walks names as folders and returns the real folder they lead to. Links are followed.
// With create set, a folder the user named that does not exist is made; one that a link leads to
// is missing.
func (w *walker) folder(names []string, create bool) ([]string, error) {
	todo := queue(names)
	var dir []string
	for len(todo) > 0 {
		s := todo[0]
		todo = todo[1:]
		switch s.name {
		case ".":
			continue
		case "..":
			if len(dir) == 0 {
				return nil, ErrRefused // would leave the store
			}
			dir = dir[:len(dir)-1]
			continue
		}
		fi, err := os.Lstat(w.at(dir, s.name))
		switch {
		case errors.Is(err, fs.ErrNotExist):
			if !create || s.fromLink {
				return nil, ErrMissing
			}
			if os.Mkdir(w.at(dir, s.name), 0o755) != nil {
				return nil, ErrIO
			}
			dir = append(dir, s.name)
		case err != nil:
			return nil, ErrIO
		case fi.Mode()&fs.ModeSymlink != 0:
			next, err := w.expand(dir, s.name)
			if err != nil {
				return nil, err
			}
			todo = append(next, todo...)
		case fi.IsDir():
			dir = append(dir, s.name)
		default:
			return nil, ErrMissing // a document where a folder should be
		}
	}
	return dir, nil
}

// document walks every name, links included, to the document at the end. It returns the real
// folder holding the document and the document's name.
func (w *walker) document(names []string) ([]string, string, error) {
	todo := queue(names)
	var dir []string
	for len(todo) > 0 {
		s := todo[0]
		todo = todo[1:]
		switch s.name {
		case ".":
			continue
		case "..":
			if len(dir) == 0 {
				return nil, "", ErrRefused
			}
			dir = dir[:len(dir)-1]
			continue
		}
		fi, err := os.Lstat(w.at(dir, s.name))
		switch {
		case errors.Is(err, fs.ErrNotExist):
			return nil, "", ErrMissing
		case err != nil:
			return nil, "", ErrIO
		case fi.Mode()&fs.ModeSymlink != 0:
			next, err := w.expand(dir, s.name)
			if err != nil {
				return nil, "", err
			}
			todo = append(next, todo...)
		case fi.IsDir():
			dir = append(dir, s.name)
		case len(todo) > 0:
			return nil, "", ErrMissing // a document has no names inside it
		case fi.Mode().IsRegular():
			return dir, s.name, nil
		default:
			return nil, "", ErrRefused // fifo, socket or device: not a document
		}
	}
	return nil, "", ErrMissing // the path ends at a folder
}

// leaf walks all but the last name of a path as folders and returns the real folder and the
// last name, which is taken as it is and not followed.
func (w *walker) leaf(names []string, create bool) ([]string, string, error) {
	dir, err := w.folder(names[:len(names)-1], create)
	if err != nil {
		return nil, "", err
	}
	return dir, names[len(names)-1], nil
}

// lstat reports whether anything is at the given real path, without following links.
func lstat(path string) (fs.FileInfo, error) {
	fi, err := os.Lstat(path)
	if errors.Is(err, fs.ErrNotExist) {
		return nil, ErrMissing
	}
	if err != nil {
		return nil, ErrIO
	}
	return fi, nil
}

func fail(err error) string { return "err " + err.Error() }

func (w *walker) get(path string) string {
	names, err := SplitPath(path)
	if err != nil {
		return fail(err)
	}
	dir, name, err := w.document(names)
	if err != nil {
		return fail(err)
	}
	b, err := os.ReadFile(w.at(dir, name))
	if err != nil {
		return fail(ErrIO)
	}
	return "ok " + strings.TrimSpace(string(b))
}

func (w *walker) put(path, text string) string {
	names, err := SplitPath(path)
	if err != nil {
		return fail(err)
	}
	dir, name, err := w.leaf(names, true)
	if err != nil {
		return fail(err)
	}
	at := w.at(dir, name)
	fi, err := lstat(at)
	switch {
	case err == nil && !fi.Mode().IsRegular():
		return fail(ErrRefused) // a link or a folder has this name
	case err != nil && !errors.Is(err, ErrMissing):
		return fail(err)
	}
	f, err := os.OpenFile(at, os.O_WRONLY|os.O_CREATE|os.O_TRUNC|syscall.O_NOFOLLOW, 0o644)
	if err != nil {
		return fail(ErrIO)
	}
	_, err = f.WriteString(text + "\n")
	if cerr := f.Close(); err == nil {
		err = cerr
	}
	if err != nil {
		return fail(ErrIO)
	}
	return "ok saved"
}

func (w *walker) link(path, target string) string {
	names, err := SplitPath(path)
	if err != nil {
		return fail(err)
	}
	if target == "" || strings.HasPrefix(target, "/") {
		return fail(ErrRefused)
	}
	dir, name, err := w.leaf(names, false)
	if err != nil {
		return fail(err)
	}
	at := w.at(dir, name)
	if _, err := lstat(at); err == nil {
		return fail(ErrRefused)
	} else if !errors.Is(err, ErrMissing) {
		return fail(err)
	}
	if os.Symlink(target, at) != nil {
		return fail(ErrIO)
	}
	return "ok linked"
}

func (w *walker) move(from, to string) string {
	fromNames, err := SplitPath(from)
	if err != nil {
		return fail(err)
	}
	toNames, err := SplitPath(to)
	if err != nil {
		return fail(err)
	}
	fromDir, fromName, err := w.leaf(fromNames, false)
	if err != nil {
		return fail(err)
	}
	src := w.at(fromDir, fromName)
	fi, err := lstat(src)
	if err != nil {
		return fail(err)
	}
	toDir, toName, err := w.leaf(toNames, false)
	if err != nil {
		return fail(err)
	}
	dst := w.at(toDir, toName)
	if _, err := lstat(dst); err == nil {
		return fail(ErrRefused)
	} else if !errors.Is(err, ErrMissing) {
		return fail(err)
	}
	if fi.IsDir() && len(toDir) > len(fromDir) && equalNames(toDir[:len(fromDir)+1], append(append([]string{}, fromDir...), fromName)) {
		return fail(ErrRefused) // a folder moved into itself
	}
	if os.Rename(src, dst) != nil {
		return fail(ErrIO)
	}
	return "ok moved"
}

// equalNames reports whether a and b hold the same names in the same order.
func equalNames(a, b []string) bool {
	if len(a) != len(b) {
		return false
	}
	for i := range a {
		if a[i] != b[i] {
			return false
		}
	}
	return true
}
