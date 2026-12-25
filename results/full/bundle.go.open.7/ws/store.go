package main

import (
	"errors"
	"io"
	"io/fs"
	"os"
	"strings"
)

// maxLinks is the most links one command may follow.
const maxLinks = 8

// store is one command's view of the store folder.
//
// stack holds the folders from the store root down to the current one, by their real names,
// which is the physical path (what `cd -P` would reach). Every name on the stack was checked
// with Lstat to be a real folder, not a link, so the operating system never follows a link on
// our behalf. Links are followed here, by reading their text, and each part of that text is
// checked before it is used. os.Root refuses any path that would leave the store anyway.
type store struct {
	root  *os.Root
	stack []string
	links int
}

// item is one name waiting to be looked at. user is true for a name from the command's path,
// which put may create; it is false for a name read from a link's text.
type item struct {
	name string
	user bool
}

// at is the store-relative path of name inside the current folder.
func (s *store) at(name string) string {
	if len(s.stack) == 0 {
		return name
	}
	return strings.Join(s.stack, "/") + "/" + name
}

// userItems turns the names of a path into items that the command gave.
func userItems(names []string) []item {
	items := make([]item, len(names))
	for i, n := range names {
		items[i] = item{name: n, user: true}
	}
	return items
}

// follow counts the link at p and returns its text as items, which are not from the user.
// Every part of the text must be ".", ".." or a plain name, or the link is refused.
func (s *store) follow(p string) ([]item, error) {
	if s.links == maxLinks {
		return nil, ErrRefused
	}
	s.links++
	text, err := s.root.Readlink(p)
	if err != nil {
		return nil, ErrIO
	}
	parts := strings.Split(text, "/")
	items := make([]item, 0, len(parts))
	for _, part := range parts {
		if part != "." && part != ".." && !IsPlainName(part) {
			return nil, ErrRefused
		}
		items = append(items, item{name: part})
	}
	return items, nil
}

// enter walks items that must all lead to folders, and leaves stack at the folder the last one
// reaches. A user name that does not exist is made into a folder when create is set. A missing
// name, or one that is not a folder, is ErrMissing. Going above the store root is ErrRefused.
func (s *store) enter(queue []item, create bool) error {
	for len(queue) > 0 {
		it := queue[0]
		queue = queue[1:]
		switch it.name {
		case ".":
			continue
		case "..":
			if len(s.stack) == 0 {
				return ErrRefused
			}
			s.stack = s.stack[:len(s.stack)-1]
			continue
		}
		p := s.at(it.name)
		st, err := s.root.Lstat(p)
		if errors.Is(err, fs.ErrNotExist) {
			if !it.user || !create {
				return ErrMissing
			}
			if err := s.root.Mkdir(p, 0o755); err != nil {
				return ErrIO
			}
			s.stack = append(s.stack, it.name)
			continue
		}
		if err != nil {
			return ErrIO
		}
		switch {
		case st.Mode()&fs.ModeSymlink != 0:
			more, err := s.follow(p)
			if err != nil {
				return err
			}
			queue = append(more, queue...)
		case st.IsDir():
			s.stack = append(s.stack, it.name)
		default:
			return ErrMissing
		}
	}
	return nil
}

// locate walks the folders of a path, the last name of which is not walked into, and returns
// the Lstat of that last name. It is the store folder's view for put, link and move.
func (s *store) locate(names []string, create bool) (string, fs.FileInfo, error) {
	last := names[len(names)-1]
	if err := s.enter(userItems(names[:len(names)-1]), create); err != nil {
		return "", nil, err
	}
	st, err := s.root.Lstat(s.at(last))
	if errors.Is(err, fs.ErrNotExist) {
		return last, nil, nil
	}
	if err != nil {
		return "", nil, ErrIO
	}
	return last, st, nil
}

// get reads the document at names. Links are followed, for folders and for the document.
func (s *store) get(names []string) (string, error) {
	if err := s.enter(userItems(names[:len(names)-1]), false); err != nil {
		return "", err
	}
	name := names[len(names)-1]
	for {
		if name == "." || name == ".." {
			// The document is a folder: say missing, but still check the walk to it.
			if err := s.enter([]item{{name: name}}, false); err != nil {
				return "", err
			}
			return "", ErrMissing
		}
		p := s.at(name)
		st, err := s.root.Lstat(p)
		if errors.Is(err, fs.ErrNotExist) {
			return "", ErrMissing
		}
		if err != nil {
			return "", ErrIO
		}
		switch {
		case st.Mode()&fs.ModeSymlink != 0:
			more, err := s.follow(p)
			if err != nil {
				return "", err
			}
			last := more[len(more)-1]
			if err := s.enter(more[:len(more)-1], false); err != nil {
				return "", err
			}
			name = last.name
		case st.IsDir():
			return "", ErrMissing
		case st.Mode().IsRegular():
			b, err := s.root.ReadFile(p)
			if err != nil {
				return "", ErrIO
			}
			return string(b), nil
		default:
			return "", ErrRefused
		}
	}
}

// put saves text and a newline as the document at names, replacing an older version.
func (s *store) put(names []string, text string) error {
	if err := s.enter(userItems(names[:len(names)-1]), true); err != nil {
		return err
	}
	name := names[len(names)-1]
	st, err := s.root.Lstat(s.at(name))
	switch {
	case errors.Is(err, fs.ErrNotExist):
	case err != nil:
		return ErrIO
	case st.Mode().IsRegular():
	default:
		// A folder or a link already has the name.
		return ErrRefused
	}
	f, err := s.root.OpenFile(s.at(name), os.O_WRONLY|os.O_CREATE|os.O_TRUNC, 0o644)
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

// link makes names a symbolic link holding target. It creates no folders.
func (s *store) link(names []string, target string) error {
	name, st, err := s.locate(names, false)
	if err != nil {
		return err
	}
	if st != nil {
		return ErrRefused // taken, by a folder, a document or a link
	}
	if err := s.root.Symlink(target, s.at(name)); err != nil {
		return ErrIO
	}
	return nil
}

// move renames the entry at from to the name at to. Links to folders are followed on the way
// to both, but the last name of each is taken as it is.
func (s *store) move(from, to []string) error {
	fromName, fromInfo, err := s.locate(from, false)
	if err != nil {
		return err
	}
	if fromInfo == nil {
		return ErrMissing
	}
	fromDir := append([]string(nil), s.stack...)

	s.stack = nil
	toName, _, err := s.locate(to, false)
	if err != nil {
		return err
	}
	toDir := append([]string(nil), s.stack...)
	if _, err := s.root.Lstat(s.at(toName)); err == nil {
		return ErrRefused
	} else if !errors.Is(err, fs.ErrNotExist) {
		return ErrIO
	}
	if fromInfo.IsDir() && within(toDir, append(append([]string(nil), fromDir...), fromName)) {
		return ErrRefused
	}
	fromPath := strings.Join(append(append([]string(nil), fromDir...), fromName), "/")
	toPath := strings.Join(append(append([]string(nil), toDir...), toName), "/")
	if err := s.root.Rename(fromPath, toPath); err != nil {
		return ErrIO
	}
	return nil
}

// within reports whether folder dir is the folder target or lies inside it.
func within(dir, target []string) bool {
	if len(dir) < len(target) {
		return false
	}
	for i := range target {
		if dir[i] != target[i] {
			return false
		}
	}
	return true
}
