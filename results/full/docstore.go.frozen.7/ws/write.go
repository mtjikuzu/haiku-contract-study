package main

import "os"

// WriteDoc saves text as the document name directly inside folder, replacing any older version.
// The text is written to a temporary file first and then renamed over the document, so a reader
// never sees a half-written document. A symlink or folder at that name is refused.
func WriteDoc(folder string, name DocName, text string) error {
	path := folder + "/" + name.s
	if st, err := os.Lstat(path); err == nil {
		if st.Mode()&os.ModeSymlink != 0 || st.IsDir() {
			return ErrRefused
		}
	} else if !os.IsNotExist(err) {
		return ErrIO
	}
	tmp, err := os.CreateTemp(folder, ".put-*")
	if err != nil {
		return ErrIO
	}
	tmpName := tmp.Name()
	_, werr := tmp.WriteString(text)
	if cerr := tmp.Close(); werr == nil {
		werr = cerr
	}
	if werr == nil {
		werr = os.Chmod(tmpName, 0o644)
	}
	if werr == nil {
		werr = os.Rename(tmpName, path)
	}
	if werr != nil {
		os.Remove(tmpName)
		return ErrIO
	}
	return nil
}
