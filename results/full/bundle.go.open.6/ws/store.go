package main

import (
	"errors"
	"io"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"syscall"
)

// MaxLinks is how many links one command may follow.
const MaxLinks = 8

// Store works in the folder root. Every folder it walks into was found by Lstat to be a real folder,
// and every name it uses is a plain name, so nothing it touches is outside root.
type Store struct {
	root  string
	links int // links followed by the current command
}

// item is a name still to be walked. Literal names come from the request; the others come from link text.
type item struct {
	name    string
	literal bool
}

// phys is the file system path of name inside the folder dir, where dir holds names from root.
// An empty name means dir itself.
func (s *Store) phys(dir []string, name string) string {
	parts := append([]string{s.root}, dir...)
	if name != "" {
		parts = append(parts, name)
	}
	return filepath.Join(parts...)
}

// with returns a new slice: dir followed by name.
func with(dir []string, name string) []string {
	out := make([]string, len(dir), len(dir)+1)
	copy(out, dir)
	return append(out, name)
}

// within reports whether dir is p or lies inside p.
func within(dir, p []string) bool {
	if len(dir) < len(p) {
		return false
	}
	for i := range p {
		if dir[i] != p[i] {
			return false
		}
	}
	return true
}

// resolve walks names from root. Folders named in the path are followed through links, and so are
// links among them, as cd -P would. The last name is followed only when follow is set. When mkdir is
// set, folders named literally in the path that are missing are created.
//
// It returns the folder that holds the last name, the last name, and what Lstat says about it (info is
// nil when it is absent). With follow set, a path that ends at a folder reached through links gives
// name "" and info nil.
func (s *Store) resolve(names []string, follow, mkdir bool) ([]string, string, fs.FileInfo, error) {
	queue := make([]item, 0, len(names))
	for _, n := range names {
		queue = append(queue, item{n, true})
	}
	dir := []string{}
	for len(queue) > 0 {
		it := queue[0]
		queue = queue[1:]
		final := len(queue) == 0
		switch it.name {
		case ".":
			continue
		case "..":
			if len(dir) == 0 {
				return nil, "", nil, ErrRefused // would leave the store
			}
			dir = dir[:len(dir)-1]
			continue
		}
		st, err := os.Lstat(s.phys(dir, it.name))
		if err != nil {
			if !errors.Is(err, fs.ErrNotExist) {
				return nil, "", nil, ErrIO
			}
			st = nil
		}
		if final && !follow {
			return dir, it.name, st, nil
		}
		if st == nil {
			switch {
			case final && it.literal:
				return dir, it.name, nil, nil
			case it.literal && mkdir:
				if err := os.Mkdir(s.phys(dir, it.name), 0o755); err != nil {
					return nil, "", nil, ErrIO
				}
				dir = with(dir, it.name)
			default:
				return nil, "", nil, ErrMissing
			}
			continue
		}
		if st.Mode()&fs.ModeSymlink != 0 {
			s.links++
			if s.links > MaxLinks {
				return nil, "", nil, ErrRefused
			}
			text, err := os.Readlink(s.phys(dir, it.name))
			if err != nil {
				return nil, "", nil, ErrIO
			}
			parts, err := ParseLinkText(text)
			if err != nil {
				return nil, "", nil, err
			}
			next := make([]item, 0, len(parts)+len(queue))
			for _, p := range parts {
				next = append(next, item{p, false})
			}
			queue = append(next, queue...)
			continue
		}
		if final {
			return dir, it.name, st, nil
		}
		if !st.IsDir() {
			return nil, "", nil, ErrMissing // not a folder, in the middle of the path
		}
		dir = with(dir, it.name)
	}
	return dir, "", nil, nil
}

func errReply(err error) string {
	return "err " + err.Error()
}

// Get returns the reply to "get PATH".
func (s *Store) Get(path string) string {
	names, err := ParsePath(path)
	if err != nil {
		return errReply(err)
	}
	s.links = 0
	dir, name, st, err := s.resolve(names, true, false)
	if err != nil {
		return errReply(err)
	}
	if name == "" || st == nil || st.IsDir() {
		return errReply(ErrMissing)
	}
	if !st.Mode().IsRegular() {
		return errReply(ErrRefused)
	}
	text, err := readNoFollow(s.phys(dir, name))
	if err != nil {
		return errReply(err)
	}
	return "ok " + strings.TrimSpace(text)
}

// Put returns the reply to "put PATH TEXT".
func (s *Store) Put(path, text string) string {
	names, err := ParsePath(path)
	if err != nil {
		return errReply(err)
	}
	s.links = 0
	dir, name, st, err := s.resolve(names, false, true)
	if err != nil {
		return errReply(err)
	}
	if st != nil && !st.Mode().IsRegular() {
		return errReply(ErrRefused) // a folder or a link already has the name
	}
	f, err := os.OpenFile(s.phys(dir, name), os.O_WRONLY|os.O_CREATE|os.O_TRUNC|syscall.O_NOFOLLOW, 0o644)
	if err != nil {
		return errReply(ErrIO)
	}
	_, werr := f.WriteString(text + "\n")
	cerr := f.Close()
	if werr != nil || cerr != nil {
		return errReply(ErrIO)
	}
	return "ok saved"
}

// Link returns the reply to "link PATH TARGET". The target is stored as text and is not checked here
// beyond being relative and non-empty; it is checked when the link is used.
func (s *Store) Link(path, target string) string {
	names, err := ParsePath(path)
	if err != nil {
		return errReply(err)
	}
	if target == "" || strings.HasPrefix(target, "/") {
		return errReply(ErrRefused)
	}
	s.links = 0
	dir, name, st, err := s.resolve(names, false, false)
	if err != nil {
		return errReply(err)
	}
	if st != nil {
		return errReply(ErrRefused)
	}
	if err := os.Symlink(target, s.phys(dir, name)); err != nil {
		return errReply(ErrIO)
	}
	return "ok linked"
}

// Move returns the reply to "move FROM TO".
func (s *Store) Move(from, to string) string {
	fromNames, err := ParsePath(from)
	if err != nil {
		return errReply(err)
	}
	toNames, err := ParsePath(to)
	if err != nil {
		return errReply(err)
	}
	s.links = 0
	fdir, fname, fst, err := s.resolve(fromNames, false, false)
	if err != nil {
		return errReply(err)
	}
	if fst == nil {
		return errReply(ErrMissing)
	}
	tdir, tname, tst, err := s.resolve(toNames, false, false)
	if err != nil {
		return errReply(err)
	}
	if tst != nil {
		return errReply(ErrRefused)
	}
	if fst.IsDir() && within(tdir, with(fdir, fname)) {
		return errReply(ErrRefused) // a folder moved into itself
	}
	if err := os.Rename(s.phys(fdir, fname), s.phys(tdir, tname)); err != nil {
		return errReply(ErrIO)
	}
	return "ok moved"
}

// readNoFollow reads the file at p, refusing to follow a link at p itself.
func readNoFollow(p string) (string, error) {
	f, err := os.OpenFile(p, os.O_RDONLY|syscall.O_NOFOLLOW, 0)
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
