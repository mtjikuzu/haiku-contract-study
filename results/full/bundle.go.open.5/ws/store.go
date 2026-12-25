package main

import (
	"errors"
	"os"
	"path/filepath"
)

// The store's operations. A path is walked from the store root one name at a time. Every folder
// reached is a real folder (never a link), so the names kept while walking always describe a real
// location below the root, and '..' is the real parent, as with `cd -P`.

// walker resolves paths in one store for one command. Links followed are counted across all the
// paths of the command.
type walker struct {
	root  string
	links int
}

// item is one name still to walk. fromLink is set for names that came from the text of a link.
type item struct {
	name     string
	fromLink bool
}

// onDisk joins names below the store root.
func (w *walker) onDisk(names ...string) string {
	return filepath.Join(append([]string{w.root}, names...)...)
}

// resolve walks names from the store root and returns the real names of the final entry, below
// the root. Symlinks are followed and each one costs a link. Every name must be a folder, except
// the last, which must be a folder too unless wantFile is set, when it must be a regular file.
// With create, missing folders named by the path itself are made; folders named in link text never are.
func (w *walker) resolve(names []string, create, wantFile bool) ([]string, error) {
	queue := make([]item, len(names))
	for i, n := range names {
		queue[i] = item{name: n}
	}
	var at []string // the real folder the walk is in, as names below the root
	for len(queue) > 0 {
		it := queue[0]
		queue = queue[1:]
		last := len(queue) == 0

		switch it.name {
		case ".":
			if last && wantFile {
				return nil, ErrMissing
			}
			continue
		case "..":
			if len(at) == 0 {
				return nil, ErrRefused // leaves the store
			}
			at = at[:len(at)-1]
			if last && wantFile {
				return nil, ErrMissing
			}
			continue
		}

		path := w.onDisk(append(at, it.name)...)
		st, err := os.Lstat(path)
		if errors.Is(err, os.ErrNotExist) {
			if !create || it.fromLink || (last && wantFile) {
				return nil, ErrMissing
			}
			if err := os.Mkdir(path, 0o755); err != nil {
				return nil, ErrIO
			}
			at = append(at, it.name)
			continue
		}
		if err != nil {
			return nil, ErrIO
		}

		switch mode := st.Mode(); {
		case mode&os.ModeSymlink != 0:
			w.links++
			if w.links > MaxLinks {
				return nil, ErrRefused
			}
			text, err := os.Readlink(path)
			if err != nil {
				return nil, ErrIO
			}
			parts, err := ParseLinkText(text)
			if err != nil {
				return nil, err
			}
			next := make([]item, 0, len(parts)+len(queue))
			for _, p := range parts {
				next = append(next, item{name: p, fromLink: true})
			}
			queue = append(next, queue...)
		case mode.IsDir():
			if last && wantFile {
				return nil, ErrMissing
			}
			at = append(at, it.name)
		case mode.IsRegular():
			if !last || !wantFile {
				return nil, ErrMissing // a file in the middle of a path, or where a folder is needed
			}
			return append(at, it.name), nil
		default:
			return nil, ErrMissing // devices, pipes and sockets are not documents
		}
	}
	if wantFile {
		return nil, ErrMissing
	}
	return at, nil
}

// getDoc returns the text of the document at names, following links.
func getDoc(root string, names []string) (string, error) {
	w := &walker{root: root}
	at, err := w.resolve(names, false, true)
	if err != nil {
		return "", err
	}
	b, err := os.ReadFile(w.onDisk(at...))
	if err != nil {
		return "", ErrIO
	}
	return string(b), nil
}

// putDoc saves text and a newline as the document at names, replacing an older version.
func putDoc(root string, names []string, text string) error {
	w := &walker{root: root}
	folder, err := w.resolve(names[:len(names)-1], true, false)
	if err != nil {
		return err
	}
	path := w.onDisk(append(folder, names[len(names)-1])...)
	st, err := os.Lstat(path)
	if err == nil && !st.Mode().IsRegular() {
		return ErrRefused // a link or a folder already has the name
	}
	if err != nil && !errors.Is(err, os.ErrNotExist) {
		return ErrIO
	}
	if err := os.WriteFile(path, []byte(text+"\n"), 0o644); err != nil {
		return ErrIO
	}
	return nil
}

// linkDoc makes the path at names a symlink whose text is target. Creates no folders.
func linkDoc(root string, names []string, target string) error {
	if err := CheckLinkTarget(target); err != nil {
		return err
	}
	w := &walker{root: root}
	folder, err := w.resolve(names[:len(names)-1], false, false)
	if err != nil {
		return err
	}
	path := w.onDisk(append(folder, names[len(names)-1])...)
	if _, err := os.Lstat(path); err == nil {
		return ErrRefused // already taken
	} else if !errors.Is(err, os.ErrNotExist) {
		return ErrIO
	}
	if err := os.Symlink(target, path); err != nil {
		return ErrIO
	}
	return nil
}

// moveDoc renames what is at from to to. Links to folders are followed on the way to both, but the
// last name of each is taken as it is. Creates no folders. FROM is looked at first.
func moveDoc(root string, from, to []string) error {
	w := &walker{root: root}
	fromFolder, err := w.resolve(from[:len(from)-1], false, false)
	if err != nil {
		return err
	}
	fromName := from[len(from)-1]
	fromPath := w.onDisk(append(fromFolder, fromName)...)
	st, err := os.Lstat(fromPath)
	if errors.Is(err, os.ErrNotExist) {
		return ErrMissing
	}
	if err != nil {
		return ErrIO
	}

	toFolder, err := w.resolve(to[:len(to)-1], false, false)
	if err != nil {
		return err
	}
	toName := to[len(to)-1]
	toPath := w.onDisk(append(toFolder, toName)...)
	if _, err := os.Lstat(toPath); err == nil {
		return ErrRefused // something is already there
	} else if !errors.Is(err, os.ErrNotExist) {
		return ErrIO
	}
	if st.IsDir() && within(toFolder, append(append([]string{}, fromFolder...), fromName)) {
		return ErrRefused // a folder moved into itself
	}
	if err := os.Rename(fromPath, toPath); err != nil {
		return ErrIO
	}
	return nil
}

// within reports whether folder is dir, or lies below it.
func within(folder, dir []string) bool {
	if len(folder) < len(dir) {
		return false
	}
	for i := range dir {
		if folder[i] != dir[i] {
			return false
		}
	}
	return true
}
