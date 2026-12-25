package main

import (
	"errors"
	"io"
	"io/fs"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"syscall"
)

// walker finds places in the store. It keeps the folder it is in as real names from the root,
// reached without following links. So ".." pops a real folder, as cd -P does, and a walk that
// would go above the root is refused at once, even if a later name would bring it back in.
type walker struct {
	root    string
	cur     []string
	follows int
}

// Place is where a walk ended. leaf is a name inside the folder dir, and info is what lies at
// leaf, or nil when nothing does. leaf is "" when the walk ended at the folder dir itself.
type Place struct {
	dir  []string
	leaf string
	info fs.FileInfo
}

type step struct {
	name     string
	fromLink bool // came from the text of a link, so it is never created
}

// physical is the real path of leaf inside dir.
func physical(root string, dir []string, leaf string) string {
	parts := append([]string{root}, dir...)
	return filepath.Join(append(parts, leaf)...)
}

// walk resolves names from the store root. Every link it meets is followed and counted. Each
// folder named in the middle must be a folder. If create is set, a folder named in the path that
// does not exist is made; folders named by a link are never made. The last name is followed only
// if followLast is set.
func (w *walker) walk(names []string, create, followLast bool) (Place, error) {
	queue := make([]step, 0, len(names))
	for _, n := range names {
		queue = append(queue, step{name: n})
	}
	for len(queue) > 0 {
		s := queue[0]
		queue = queue[1:]
		final := len(queue) == 0
		switch s.name {
		case ".":
			continue
		case "..":
			if len(w.cur) == 0 {
				return Place{}, ErrRefused
			}
			w.cur = w.cur[:len(w.cur)-1]
			continue
		}
		p := physical(w.root, w.cur, s.name)
		info, err := os.Lstat(p)
		if errors.Is(err, fs.ErrNotExist) {
			if final {
				return Place{dir: slices.Clone(w.cur), leaf: s.name}, nil
			}
			if !create || s.fromLink {
				return Place{}, ErrMissing
			}
			if err := os.Mkdir(p, 0o755); err != nil {
				return Place{}, ErrIO
			}
			w.cur = append(slices.Clone(w.cur), s.name)
			continue
		}
		if err != nil {
			return Place{}, ErrIO
		}
		if info.Mode()&fs.ModeSymlink != 0 && (!final || followLast) {
			w.follows++
			if w.follows > MaxFollows {
				return Place{}, ErrRefused
			}
			text, err := os.Readlink(p)
			if err != nil {
				return Place{}, ErrIO
			}
			parts, err := LinkParts(text)
			if err != nil {
				return Place{}, err
			}
			next := make([]step, 0, len(parts)+len(queue))
			for _, part := range parts {
				next = append(next, step{name: part, fromLink: true})
			}
			queue = append(next, queue...)
			continue
		}
		if info.IsDir() && !final {
			w.cur = append(slices.Clone(w.cur), s.name)
			continue
		}
		if !final {
			return Place{}, ErrMissing // not a folder, in the middle of a path
		}
		return Place{dir: slices.Clone(w.cur), leaf: s.name, info: info}, nil
	}
	return Place{dir: slices.Clone(w.cur)}, nil
}

// fail turns an error from the contract into a reply.
func fail(err error) string {
	return "err " + err.Error()
}

// readNoFollow reads a regular file, refusing to follow a symlink at the last step.
func readNoFollow(path string) (string, error) {
	f, err := os.OpenFile(path, os.O_RDONLY|syscall.O_NOFOLLOW, 0)
	if errors.Is(err, syscall.ELOOP) {
		return "", ErrRefused
	}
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

func get(root, rawPath string) string {
	names, err := ParsePath(rawPath)
	if err != nil {
		return fail(err)
	}
	place, err := (&walker{root: root}).walk(names, false, true)
	if err != nil {
		return fail(err)
	}
	if place.info == nil || !place.info.Mode().IsRegular() {
		return fail(ErrMissing)
	}
	text, err := readNoFollow(physical(root, place.dir, place.leaf))
	if err != nil {
		return fail(err)
	}
	return "ok " + strings.TrimSpace(text)
}

func put(root, rawPath, text string) string {
	names, err := ParsePath(rawPath)
	if err != nil {
		return fail(err)
	}
	place, err := (&walker{root: root}).walk(names, true, false)
	if err != nil {
		return fail(err)
	}
	if place.leaf == "" || (place.info != nil && !place.info.Mode().IsRegular()) {
		return fail(ErrRefused) // a link or a folder already has the name
	}
	f, err := os.OpenFile(physical(root, place.dir, place.leaf), os.O_WRONLY|os.O_CREATE|os.O_TRUNC|syscall.O_NOFOLLOW, 0o644)
	if err != nil {
		return fail(ErrIO)
	}
	_, werr := f.WriteString(text + "\n")
	if cerr := f.Close(); werr != nil || cerr != nil {
		return fail(ErrIO)
	}
	return "ok saved"
}

func link(root, args string) string {
	rawPath, target, found := strings.Cut(args, " ")
	if !found {
		return "err command"
	}
	names, err := ParsePath(rawPath)
	if err != nil {
		return fail(err)
	}
	if target == "" || strings.HasPrefix(target, "/") {
		return fail(ErrRefused)
	}
	place, err := (&walker{root: root}).walk(names, false, false)
	if err != nil {
		return fail(err)
	}
	if place.leaf == "" || place.info != nil {
		return fail(ErrRefused) // already taken
	}
	if err := os.Symlink(target, physical(root, place.dir, place.leaf)); err != nil {
		return fail(ErrIO)
	}
	return "ok linked"
}

func move(root, args string) string {
	rawFrom, rawTo, found := strings.Cut(args, " ")
	if !found {
		return "err command"
	}
	from, err := ParsePath(rawFrom)
	if err != nil {
		return fail(err)
	}
	to, err := ParsePath(rawTo)
	if err != nil {
		return fail(err)
	}
	w := &walker{root: root}
	src, err := w.walk(from, false, false)
	if err != nil {
		return fail(err)
	}
	if src.leaf == "" || src.info == nil {
		return fail(ErrMissing)
	}
	w.cur = nil // the follow budget is shared; the folder starts again at the root
	dst, err := w.walk(to, false, false)
	if err != nil {
		return fail(err)
	}
	if dst.leaf == "" || dst.info != nil {
		return fail(ErrRefused) // something is already at TO
	}
	if src.info.IsDir() {
		moved := append(slices.Clone(src.dir), src.leaf)
		if len(dst.dir) >= len(moved) && slices.Equal(dst.dir[:len(moved)], moved) {
			return fail(ErrRefused) // a folder moved into itself
		}
	}
	if err := os.Rename(physical(root, src.dir, src.leaf), physical(root, dst.dir, dst.leaf)); err != nil {
		return fail(ErrIO)
	}
	return "ok moved"
}
