package nxpcredentials

import (
	"errors"
	"os"
	"path/filepath"
	"syscall"
)

// Other users cannot substitute an ancestor while the SDK later opens files by
// name. Root/current-user mutation remains outside this cooperative boundary.
// Root-owned sticky /tmp is allowed, with every child independently checked.
func safeCredentialAncestry(path string) error {
	for {
		info, err := os.Lstat(path)
		if err != nil || !info.IsDir() {
			return errors.New("unsafe credential ancestry")
		}
		owner, ok := info.Sys().(*syscall.Stat_t)
		if !ok || (owner.Uid != 0 && owner.Uid != uint32(os.Geteuid())) {
			return errors.New("untrusted credential ancestor owner")
		}
		if info.Mode().Perm()&0022 != 0 && !(owner.Uid == 0 && info.Mode()&os.ModeSticky != 0) {
			return errors.New("writable credential ancestor")
		}
		parent := filepath.Dir(path)
		if parent == path {
			return nil
		}
		path = parent
	}
}
