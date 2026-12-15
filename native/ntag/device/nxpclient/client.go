// Package nxpclient provides an evaluation-only one-shot NXP signing client.
package nxpclient

import (
	"bytes"
	"context"
	"crypto/sha256"
	"errors"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"strconv"
	"strings"
	"syscall"
	"time"

	"ipi.local/r1-native/device/nxpcredentials"
	"ipi.local/r1-native/proof"
)

type Config struct {
	Executable            string
	ExecutableSHA256      [32]byte
	PrivateParent, Reader string
	Slot                  uint8
	Timeout               time.Duration
	Now                   func() time.Time
	Credentials           nxpcredentials.Config
	Bundle                nxpcredentials.Bundle
}
type Request struct {
	Key, Payload []byte
	Expected     proof.Expected
}

var (
	ErrConfig      = errors.New("invalid explicit worker configuration")
	ErrPin         = errors.New("worker executable pin or file rejected")
	ErrWorker      = errors.New("worker failed or outcome unknown; do not retry automatically")
	ErrResponse    = errors.New("invalid or excessive worker output")
	ErrSignature   = errors.New("returned signature or refreshed intent rejected")
	ErrIntent      = errors.New("unsigned intent rejected")
	ErrCredentials = errors.New("worker credentials rejected")
)

// Sign makes one attempt and returns only a verified low-S wire signature. All
// trust pins, expected operation, clock and inputs must come from trusted caller
// configuration and must not be concurrently mutated. It never submits a tx.
// Unknown outcomes require explicit reconciliation, never an automatic retry.
func Sign(ctx context.Context, cfg Config, request Request) (signature []byte, retErr error) {
	return sign(ctx, cfg, request, nil)
}

// check is an internal additional authorization bound to the frozen request.
// It runs at all existing clock checkpoints, without adding clock reads.
func sign(ctx context.Context, cfg Config, request Request, check func(time.Time) error) (signature []byte, retErr error) {
	return signValidated(ctx, cfg, request, check,
		func(key, payload []byte, now time.Time) error {
			_, err := proof.ValidateUnsignedIntent(key, payload, request.Expected, now.UnixMilli())
			return err
		},
		func(key, payload, sig []byte, now time.Time) ([]byte, error) {
			return proof.VerifyDeviceIntent(key, payload, sig, proof.DeviceRawP256V1, request.Expected, now.UnixMilli())
		})
}

// Only package-owned, purpose-specific entry points supply these validators.
// External callers cannot turn the worker into an unreviewed raw-sign oracle.
func signValidated(ctx context.Context, cfg Config, request Request, check func(time.Time) error,
	validate func([]byte, []byte, time.Time) error,
	verify func([]byte, []byte, []byte, time.Time) ([]byte, error),
) (signature []byte, retErr error) {
	if ctx == nil || cfg.Now == nil || cfg.Timeout <= 0 || cfg.Timeout > 12*time.Second || cfg.Slot > 4 || !filepath.IsAbs(cfg.Executable) || cfg.ExecutableSHA256 == ([32]byte{}) || !validReader(cfg.Reader) {
		return nil, ErrConfig
	}
	if len(request.Key) != 33 || len(request.Payload) == 0 || len(request.Payload) > 4096 {
		return nil, ErrIntent
	}
	key, payload := bytes.Clone(request.Key), bytes.Clone(request.Payload)
	now := cfg.Now()
	if now.IsZero() {
		return nil, ErrConfig
	}
	if check != nil {
		if err := check(now); err != nil {
			return nil, err
		}
	}
	if err := validate(key, payload, now); err != nil {
		return nil, ErrIntent
	}
	if ctx.Err() != nil {
		return nil, ErrWorker
	}
	snapshot, err := nxpcredentials.PrepareEvaluation(cfg.PrivateParent, cfg.Credentials, cfg.Bundle, now)
	if err != nil {
		return nil, ErrCredentials
	}
	defer func() {
		if err := snapshot.Close(); err != nil {
			signature = nil
			retErr = errors.Join(retErr, errors.New("worker credential cleanup failed; inspect private parent"))
		}
	}()
	executable, err := pinExecutable(cfg.Executable, snapshot.Directory(), cfg.ExecutableSHA256)
	if err != nil {
		return nil, ErrPin
	}
	before := cfg.Now()
	if before.IsZero() || before.Before(now) {
		return nil, ErrIntent
	}
	if err := validate(key, payload, before); err != nil {
		return nil, ErrIntent
	}
	if err := nxpcredentials.ValidateEvaluation(cfg.Credentials, cfg.Bundle, before); err != nil {
		return nil, ErrCredentials
	}
	if check != nil {
		if err := check(before); err != nil {
			return nil, err
		}
	}
	processCtx, cancel := context.WithTimeout(ctx, cfg.Timeout)
	defer cancel()
	digest := sha256.Sum256(payload)
	frame := append([]byte{0, 0, 0, 33, 1}, digest[:]...)
	cmd := exec.CommandContext(processCtx, executable, "--evaluation-v1", snapshot.Directory(), cfg.Reader, strconv.Itoa(int(cfg.Slot)))
	cmd.Env = []string{"PATH=/nonexistent", "LANG=C"}
	cmd.WaitDelay = time.Second
	cmd.Stdin = bytes.NewReader(frame)
	stdout, stderr := boundedOutput{limit: 69}, boundedOutput{limit: 1024}
	cmd.Stdout = &stdout
	cmd.Stderr = &stderr
	if processCtx.Err() != nil {
		return nil, ErrWorker
	}
	err = cmd.Run()
	if stdout.overflow || stderr.overflow {
		return nil, ErrResponse
	}
	if err != nil || processCtx.Err() != nil {
		return nil, ErrWorker
	}
	if len(stderr.data) != 0 || len(stdout.data) != 69 || !bytes.Equal(stdout.data[:5], []byte{0, 0, 0, 65, 1}) {
		return nil, ErrResponse
	}
	fresh := cfg.Now()
	if fresh.IsZero() || fresh.Before(before) {
		return nil, ErrSignature
	}
	if check != nil {
		if err := check(fresh); err != nil {
			return nil, err
		}
	}
	signature, err = verify(key, payload, stdout.data[5:], fresh)
	if err != nil {
		return nil, ErrSignature
	}
	if err := nxpcredentials.ValidateEvaluation(cfg.Credentials, cfg.Bundle, fresh); err != nil {
		return nil, ErrCredentials
	}
	return signature, nil
}

func validReader(path string) bool {
	if len(path) <= 8 || len(path) >= 128 || !strings.HasPrefix(path, "/dev/tty") {
		return false
	}
	for _, c := range path[8:] {
		if !(c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z' || c >= '0' && c <= '9' || c == '_' || c == '-' || c == '.') {
			return false
		}
	}
	return true
}

// Copy checked bytes into the private per-call snapshot before execution. The
// supplied hash must identify a trusted build, not unauthenticated discovery.
// Same-owner/root compromise and replacement of dynamic dependencies are outside
// this local boundary; deployment must protect the runtime closure separately.
func pinExecutable(source, parent string, want [32]byte) (string, error) {
	fd, err := syscall.Open(source, syscall.O_RDONLY|syscall.O_NONBLOCK|syscall.O_NOFOLLOW|syscall.O_CLOEXEC, 0)
	if err != nil {
		return "", err
	}
	input := os.NewFile(uintptr(fd), source)
	defer input.Close()
	st, err := input.Stat()
	if err != nil {
		return "", err
	}
	owner, ok := st.Sys().(*syscall.Stat_t)
	const maximum int64 = 128 << 20
	if !ok || !st.Mode().IsRegular() || st.Mode().Perm()&0022 != 0 || st.Mode().Perm()&0111 == 0 || (owner.Uid != 0 && owner.Uid != uint32(os.Geteuid())) || st.Size() <= 0 || st.Size() > maximum {
		return "", ErrPin
	}
	destination := filepath.Join(parent, "session-worker")
	output, err := os.OpenFile(destination, os.O_WRONLY|os.O_CREATE|os.O_EXCL, 0500)
	if err != nil {
		return "", err
	}
	hash := sha256.New()
	n, copyErr := io.Copy(io.MultiWriter(output, hash), io.LimitReader(input, maximum+1))
	closeErr := output.Close()
	if copyErr != nil || closeErr != nil || n != st.Size() || !bytes.Equal(hash.Sum(nil), want[:]) {
		return "", ErrPin
	}
	return destination, nil
}

type boundedOutput struct {
	data     []byte
	limit    int
	overflow bool
}

func (b *boundedOutput) Write(p []byte) (int, error) {
	remaining := b.limit - len(b.data)
	if len(p) > remaining {
		b.data = append(b.data, p[:remaining]...)
		b.overflow = true
		return remaining, ErrResponse
	}
	b.data = append(b.data, p...)
	return len(p), nil
}
