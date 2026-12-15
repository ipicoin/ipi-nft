// Package nxpcredentials prepares explicit host credentials for the pinned
// NXP NIST evaluation profile. It does not authenticate or provision a chip.
package nxpcredentials

import (
	"errors"
	"os"
	"path/filepath"
	"sync"
	"syscall"
	"time"
)

const EvaluationProfile = "nxp-ntag-x-dna/nxmw-c167a961/host-nist-evaluation-v1"

type Config struct {
	Profile          string
	HostRootSHA256   [32]byte
	DeviceRootSHA256 [32]byte
}

type Bundle struct {
	PrivateKeyDER, HostLeafDER, HostRootDER, DeviceRootDER []byte
	HostIntermediatesDER                                   [][]byte // Parent first, then grandparent if present.
}

// ValidateEvaluation rechecks bounded explicit trust/key/chain inputs at a fresh
// trusted time without creating files. Inputs must not be concurrently mutated.
func ValidateEvaluation(cfg Config, bundle Bundle, now time.Time) error {
	_, err := validatedFiles(cfg, bundle, now)
	return err
}

// Snapshot is private local credential storage, not hardware/attestation evidence.
// Stop all consumers before Close. The owner/administrator remains trusted.
type Snapshot struct {
	mu        sync.Mutex
	directory string
}

func (s *Snapshot) Directory() string {
	if s == nil {
		return ""
	}
	s.mu.Lock()
	defer s.mu.Unlock()
	return s.directory
}
func (s *Snapshot) Close() error {
	if s == nil {
		return nil
	}
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.directory == "" {
		return nil
	}
	if err := os.RemoveAll(s.directory); err != nil {
		return errors.New("credential cleanup failed")
	}
	s.directory = ""
	return nil
}

// PrepareEvaluation validates caller-provided trust and credentials before any
// output is created. Inputs and parent path must not be concurrently mutated.
// Root pins must come from authenticated configuration, never the same input's
// unauthenticated discovery. No system roots, SDK defaults or network are used.
func PrepareEvaluation(parent string, cfg Config, bundle Bundle, now time.Time) (_ *Snapshot, retErr error) {
	files, err := validatedFiles(cfg, bundle, now)
	if err != nil {
		return nil, err
	}
	parent, err = filepath.Abs(parent)
	if err != nil {
		return nil, errors.New("invalid credential parent")
	}
	st, err := os.Lstat(parent)
	if err != nil || !st.IsDir() || st.Mode().Perm() != 0700 {
		return nil, errors.New("credential parent must be private directory")
	}
	owner, ok := st.Sys().(*syscall.Stat_t)
	if !ok || owner.Uid != uint32(os.Geteuid()) {
		return nil, errors.New("credential parent ownership mismatch")
	}
	if err := safeCredentialAncestry(parent); err != nil {
		return nil, err
	}
	directory, err := os.MkdirTemp(parent, "ipi-nxp-credentials-")
	if err != nil {
		return nil, errors.New("credential directory creation failed")
	}
	committed := false
	defer func() {
		if !committed {
			if cleanupErr := os.RemoveAll(directory); cleanupErr != nil {
				retErr = errors.Join(retErr, errors.New("credential cleanup failed; inspect private parent"))
			}
		}
	}()
	if len(directory) >= 150 {
		return nil, errors.New("credential path exceeds SDK bound")
	}
	path := filepath.Join(directory, "cert_and_key", "nist_p")
	if err := os.MkdirAll(path, 0700); err != nil {
		return nil, errors.New("credential layout creation failed")
	}
	for name, der := range files {
		f, e := os.OpenFile(filepath.Join(path, name), os.O_WRONLY|os.O_CREATE|os.O_EXCL, 0600)
		if e != nil {
			return nil, errors.New("credential file creation failed")
		}
		n, e := f.Write(der)
		closeErr := f.Close()
		if e != nil || n != len(der) || closeErr != nil {
			return nil, errors.New("credential file write failed")
		}
	}
	committed = true
	return &Snapshot{directory: directory}, nil
}
