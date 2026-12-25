package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// fixture builds a store with documents, folders and the awkward symlinks that other tools
// leave behind. It returns the store root. The file outside.txt sits outside the store.
func fixture(t *testing.T) string {
	t.Helper()
	base := t.TempDir()
	root := filepath.Join(base, "store")
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	write := func(p, s string) {
		must(os.MkdirAll(filepath.Dir(p), 0o755))
		must(os.WriteFile(p, []byte(s), 0o644))
	}
	link := func(p, target string) {
		must(os.MkdirAll(filepath.Dir(p), 0o755))
		must(os.Symlink(target, p))
	}
	write(filepath.Join(base, "outside.txt"), "outside")
	write(filepath.Join(root, "hello.txt"), "hi there\n")
	write(filepath.Join(root, "reports", "2026", "q3.txt"), "up\n")
	write(filepath.Join(root, "a", "b", "c", "deep.txt"), "deep\n")

	link(filepath.Join(root, "abs.txt"), "/etc/passwd")
	link(filepath.Join(root, "esc.txt"), "../outside.txt")
	link(filepath.Join(root, "back.txt"), "../store/hello.txt")
	link(filepath.Join(root, "self.txt"), "self.txt")
	link(filepath.Join(root, "ghost.txt"), "nothere.txt")
	link(filepath.Join(root, "bad.txt"), "re ports/x")
	link(filepath.Join(root, "hid.txt"), "a/.hidden")
	link(filepath.Join(root, "trail.txt"), "reports/")
	link(filepath.Join(root, "fold"), "reports")
	link(filepath.Join(root, "mid.txt"), "hello.txt/x")
	link(filepath.Join(root, "r"), "reports/2026")
	link(filepath.Join(root, "viaR"), "r/..")
	link(filepath.Join(root, "toroot"), "a/..")
	link(filepath.Join(root, "dirup"), "..")
	link(filepath.Join(root, "escdir"), "..")
	link(filepath.Join(root, "a", "b", "up"), "../../hello.txt")
	link(filepath.Join(root, "lnk"), "a/b")
	link(filepath.Join(root, "ghostdir"), "nowhere")
	// A chain of links, each one hop from the next, ending at hello.txt.
	for i := 0; i < 8; i++ {
		next := "e" + string(rune('1'+i)) + ".txt"
		if i == 7 {
			next = "hello.txt"
		}
		link(filepath.Join(root, "e"+string(rune('0'+i))+".txt"), next)
	}
	for i := 0; i < 9; i++ {
		next := "f" + string(rune('1'+i)) + ".txt"
		if i == 8 {
			next = "hello.txt"
		}
		link(filepath.Join(root, "f"+string(rune('0'+i))+".txt"), next)
	}
	return root
}

func TestStore(t *testing.T) {
	root := fixture(t)
	cases := []struct {
		name, in, out string
	}{
		{"get through absolute link", "get abs.txt", "err refused"},
		{"get escaping link", "get esc.txt", "err refused"},
		{"get link that comes back in", "get back.txt", "err refused"},
		{"get self loop", "get self.txt", "err refused"},
		{"get dangling link", "get ghost.txt", "err missing"},
		{"get link with a space", "get bad.txt", "err refused"},
		{"get link with a hidden part", "get hid.txt", "err refused"},
		{"get link with an empty part", "get trail.txt", "err refused"},
		{"get through folder link", "get fold/2026/q3.txt", "ok up"},
		{"get folder link is a folder", "get fold", "err missing"},
		{"link to file in the middle", "get mid.txt", "err missing"},
		{"dotdot climbs physically", "get a/b/up", "ok hi there"},
		{"link ending in dotdot is a folder", "get toroot", "err missing"},
		{"dotdot from a link to a folder", "get viaR/2026/q3.txt", "ok up"},
		{"dotdot from link is physical", "get viaR/q3.txt", "err missing"},
		{"dotdot out of the store", "get dirup", "err refused"},
		{"8 links ok", "get e0.txt", "ok hi there"},
		{"9 links refused", "get f0.txt", "err refused"},
		{"9 names refused", "get a/b/c/d/e/f/g/h/i", "err refused"},
		{"8 names missing", "get a/b/c/d/e/f/g/h", "err missing"},
		{"empty part refused", "get a//b", "err refused"},
		{"dotdot in customer path refused", "get ../hello.txt", "err refused"},
		{"put through dangling link missing", "put ghostdir/x.txt t", "err missing"},
		{"put through escaping link refused", "put escdir/x.txt t", "err refused"},
		{"get through escaping folder link refused", "get escdir/outside.txt", "err refused"},
		{"put over link refused", "put ghost.txt t", "err refused"},
		{"put through folder link", "put fold/new.txt via fold", "ok saved"},
		{"put through folder link reads back", "get reports/new.txt", "ok via fold"},
		{"put over folder refused", "put a t", "err refused"},
		{"put creates folders", "put n1/n2/x.txt deep text", "ok saved"},
		{"put creates folders reads back", "get n1/n2/x.txt", "ok deep text"},
		{"link refuses taken name", "link hello.txt x", "err refused"},
		{"link refuses dangling taken name", "link ghost.txt y", "err refused"},
		{"link absolute refused", "link abs2.txt /etc", "err refused"},
		{"link missing parent", "link nope/x.txt y", "err missing"},
		{"link through file refused as missing", "link hello.txt/x.txt y", "err missing"},
		{"link creates", "link fresh.txt reports/2026/q3.txt", "ok linked"},
		{"link follows new link", "get fresh.txt", "ok up"},
		{"move link moves the link", "move ghost.txt ghost2.txt", "ok moved"},
		{"moved link still dangling", "get ghost2.txt", "err missing"},
		{"move through folder link", "move fold/2026/q3.txt moved.txt", "ok moved"},
		{"moved document", "get moved.txt", "ok up"},
		{"move away leaves nothing", "get reports/2026/q3.txt", "err missing"},
		{"move folder into itself via link", "move a lnk/x", "err refused"},
		{"move folder into itself", "move a a/b/x", "err refused"},
		{"move missing source is missing", "move nope.txt z.txt", "err missing"},
		{"move source checked first", "move nope.txt hello.txt", "err missing"},
		{"move onto taken name refused", "move hello.txt a", "err refused"},
		{"move folder", "move reports r2", "ok moved"},
		{"moved folder takes a document", "put r2/2026/again.txt z", "ok saved"},
		{"moved folder reads back", "get r2/2026/again.txt", "ok z"},
		{"old folder name is gone", "get reports/2026/again.txt", "err missing"},
		{"unknown command", "frobnicate", "err command"},
		{"put without text", "put hello.txt", "err command"},
	}
	var in, out strings.Builder
	in.WriteString("root " + root + "\n")
	for _, c := range cases {
		in.WriteString(c.in + "\n")
		out.WriteString(c.out + "\n")
	}
	got := run(in.String())
	want := out.String()
	gotLines := strings.Split(got, "\n")
	wantLines := strings.Split(want, "\n")
	for i, c := range cases {
		if i >= len(gotLines) || gotLines[i] != wantLines[i] {
			g := ""
			if i < len(gotLines) {
				g = gotLines[i]
			}
			t.Errorf("%s: %q -> %q, want %q", c.name, c.in, g, c.out)
		}
	}

	// Nothing outside the store was read or changed.
	b, err := os.ReadFile(filepath.Join(filepath.Dir(root), "outside.txt"))
	if err != nil || string(b) != "outside" {
		t.Errorf("outside.txt changed: %q %v", b, err)
	}
	entries, _ := os.ReadDir(filepath.Dir(root))
	if len(entries) != 2 {
		t.Errorf("something was created outside the store: %v", entries)
	}
}
