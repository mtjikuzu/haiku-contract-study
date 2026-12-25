// The commands that change or read the store: get, put, link and move. Each one walks its path
// from the store root. The walk looks at each name with Lstat and reads link text itself, so the
// OS never follows a link, and it never leaves the store folder.

package main

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"syscall"
)

const (
	maxNames = 8 // names in a path
	maxLinks = 8 // links one command may follow
)

// item is one name waiting to be walked.
type item struct {
	name string
	link bool // came from a link's text: it must exist, and is never created
}

// resolver is the state of one command: the physical store folder, and the links followed so far.
// A move walks two paths with the same resolver, so both share the one link budget.
type resolver struct {
	root  string
	links int
}

// walk is one path being walked. cur is the physical folder reached, as names from the store root.
// It only ever holds real folders, never links, so ".." is the folder that really holds the current
// one. queue holds what is left to walk; its last item is the name the command acts on.
type walk struct {
	r     *resolver
	cur   []string
	queue []item
}

func fail(err error) string { return "err " + err.Error() }

func isNotExist(err error) bool {
	return err != nil && (errors.Is(err, fs.ErrNotExist) || errors.Is(err, syscall.ENOTDIR))
}

// lowErr maps an OS error to missing, or to io for anything else.
func lowErr(err error) error {
	if isNotExist(err) {
		return ErrMissing
	}
	return ErrIO
}

// parsePath splits a path of 1 to 8 plain names joined by '/'. Anything else is refused.
func parsePath(s string) ([]string, error) {
	parts := strings.Split(s, "/")
	if len(parts) > maxNames {
		return nil, ErrRefused
	}
	for _, p := range parts {
		if !IsPlainName(p) {
			return nil, ErrRefused
		}
	}
	return parts, nil
}

// newResolver finds the physical store folder. Links in its own path are resolved once here.
func newResolver(root string) (*resolver, error) {
	abs, err := filepath.Abs(root)
	if err != nil {
		return nil, ErrIO
	}
	phys, err := filepath.EvalSymlinks(abs)
	if err != nil {
		return nil, lowErr(err)
	}
	st, err := os.Stat(phys)
	if err != nil {
		return nil, lowErr(err)
	}
	if !st.IsDir() {
		return nil, ErrMissing
	}
	return &resolver{root: phys}, nil
}

func (r *resolver) walk(parts []string) *walk {
	q := make([]item, len(parts))
	for i, p := range parts {
		q[i] = item{name: p}
	}
	return &walk{r: r, queue: q}
}

// real is the physical path of name directly inside the folder reached so far.
func (w *walk) real(name string) string {
	parts := append([]string{w.r.root}, w.cur...)
	return filepath.Join(append(parts, name)...)
}

// up moves to the folder that really holds the current one. Above the store is refused.
func (w *walk) up() error {
	if len(w.cur) == 0 {
		return ErrRefused
	}
	w.cur = w.cur[:len(w.cur)-1]
	return nil
}

// follow puts the text of the link at path at the front of the queue. The caller has already
// taken the link off the queue. Every part of the text must be ".", ".." or a plain name.
func (w *walk) follow(path string) error {
	w.r.links++
	if w.r.links > maxLinks {
		return ErrRefused
	}
	text, err := os.Readlink(path)
	if err != nil {
		return ErrIO
	}
	parts := strings.Split(text, "/")
	items := make([]item, 0, len(parts))
	for _, p := range parts {
		if p != "." && p != ".." && !IsPlainName(p) {
			return ErrRefused
		}
		items = append(items, item{name: p, link: true})
	}
	w.queue = append(items, w.queue...)
	return nil
}

// stepFolder walks the front name, which is not the last one. What it names must be a folder.
// With create, a missing folder named by the path itself is made; one reached through a link is not.
func (w *walk) stepFolder(create bool) error {
	it := w.queue[0]
	w.queue = w.queue[1:]
	switch it.name {
	case ".":
		return nil
	case "..":
		return w.up()
	}
	path := w.real(it.name)
	st, err := os.Lstat(path)
	if err != nil {
		if !isNotExist(err) {
			return ErrIO
		}
		if !create || it.link {
			return ErrMissing
		}
		if err := os.Mkdir(path, 0o755); err != nil {
			return ErrIO
		}
		w.cur = append(w.cur, it.name)
		return nil
	}
	switch {
	case st.Mode()&fs.ModeSymlink != 0:
		return w.follow(path)
	case st.IsDir():
		w.cur = append(w.cur, it.name)
		return nil
	}
	return ErrMissing // not a folder, in the middle of a path
}

// folders walks every name but the last. The last one is left at the front of the queue.
func (w *walk) folders(create bool) error {
	for len(w.queue) > 1 {
		if err := w.stepFolder(create); err != nil {
			return err
		}
	}
	return nil
}

// document follows the last name too, through any links, and returns the text it ends at.
func (w *walk) document() (string, error) {
	for {
		if err := w.folders(false); err != nil {
			return "", err
		}
		it := w.queue[0]
		switch it.name {
		case ".":
			return "", ErrMissing
		case "..":
			if err := w.up(); err != nil {
				return "", err
			}
			return "", ErrMissing
		}
		path := w.real(it.name)
		st, err := os.Lstat(path)
		if err != nil {
			return "", lowErr(err)
		}
		switch {
		case st.Mode()&fs.ModeSymlink != 0:
			w.queue = w.queue[1:]
			if err := w.follow(path); err != nil {
				return "", err
			}
		case st.Mode().IsRegular():
			b, err := os.ReadFile(path)
			if err != nil {
				return "", ErrIO
			}
			return string(b), nil
		case st.IsDir():
			return "", ErrMissing
		default:
			return "", ErrRefused
		}
	}
}

// within reports whether folder is cur or a folder above it.
func within(cur, folder []string) bool {
	if len(cur) < len(folder) {
		return false
	}
	for i := range folder {
		if cur[i] != folder[i] {
			return false
		}
	}
	return true
}

func get(root, raw string) string {
	parts, err := parsePath(raw)
	if err != nil {
		return fail(err)
	}
	r, err := newResolver(root)
	if err != nil {
		return fail(err)
	}
	text, err := r.walk(parts).document()
	if err != nil {
		return fail(err)
	}
	return "ok " + strings.TrimSpace(text)
}

func put(root, raw, text string) string {
	parts, err := parsePath(raw)
	if err != nil {
		return fail(err)
	}
	r, err := newResolver(root)
	if err != nil {
		return fail(err)
	}
	w := r.walk(parts)
	if err := w.folders(true); err != nil {
		return fail(err)
	}
	path := w.real(w.queue[0].name)
	st, err := os.Lstat(path)
	if err == nil && !st.Mode().IsRegular() {
		return fail(ErrRefused) // a folder, a link or something else has the name
	}
	if err != nil && !isNotExist(err) {
		return fail(ErrIO)
	}
	f, err := os.OpenFile(path, os.O_WRONLY|os.O_CREATE|os.O_TRUNC|syscall.O_NOFOLLOW, 0o644)
	if err != nil {
		return fail(ErrIO)
	}
	_, werr := f.WriteString(text + "\n")
	cerr := f.Close()
	if werr != nil || cerr != nil {
		return fail(ErrIO)
	}
	return "ok saved"
}

func link(root, raw, target string) string {
	if target == "" || strings.HasPrefix(target, "/") {
		return fail(ErrRefused)
	}
	parts, err := parsePath(raw)
	if err != nil {
		return fail(err)
	}
	r, err := newResolver(root)
	if err != nil {
		return fail(err)
	}
	w := r.walk(parts)
	if err := w.folders(false); err != nil {
		return fail(err)
	}
	path := w.real(w.queue[0].name)
	if _, err := os.Lstat(path); err == nil {
		return fail(ErrRefused) // taken: by a folder, a document, or a link, even a broken one
	} else if !isNotExist(err) {
		return fail(ErrIO)
	}
	if err := os.Symlink(target, path); err != nil {
		return fail(ErrIO)
	}
	return "ok linked"
}

func move(root, rawFrom, rawTo string) string {
	from, err := parsePath(rawFrom)
	if err != nil {
		return fail(err)
	}
	to, err := parsePath(rawTo)
	if err != nil {
		return fail(err)
	}
	r, err := newResolver(root)
	if err != nil {
		return fail(err)
	}

	// FROM is looked at first.
	wf := r.walk(from)
	if err := wf.folders(false); err != nil {
		return fail(err)
	}
	fromName := wf.queue[0].name
	fromPath := wf.real(fromName)
	fst, err := os.Lstat(fromPath)
	if err != nil {
		return fail(lowErr(err))
	}

	wt := r.walk(to)
	if err := wt.folders(false); err != nil {
		return fail(err)
	}
	toPath := wt.real(wt.queue[0].name)
	if _, err := os.Lstat(toPath); err == nil {
		return fail(ErrRefused)
	} else if !isNotExist(err) {
		return fail(ErrIO)
	}
	if fst.IsDir() {
		fromDir := append(append([]string(nil), wf.cur...), fromName)
		if within(wt.cur, fromDir) {
			return fail(ErrRefused) // a folder moved into itself
		}
	}
	if err := os.Rename(fromPath, toPath); err != nil {
		return fail(ErrIO)
	}
	return "ok moved"
}
