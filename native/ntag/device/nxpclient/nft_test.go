package nxpclient

import (
	"bytes"
	"context"
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/rand"
	"crypto/sha256"
	"crypto/x509"
	"crypto/x509/pkix"
	"encoding/hex"
	"errors"
	"io"
	"math/big"
	"os"
	"path/filepath"
	"testing"
	"time"

	"ipi.local/r1-native/device/nxpcredentials"
)

// Public ipi-nft-chip-v2 interoperability fixture from protocol/vectors.json.
const (
	nftKey       = "031e18532fd4754c02f3041d9c75ceb33b83ffd81ac7ce4fe882ccb1c98bc5896e"
	nftBinding   = "7e7f031740e757c716811d08542357654045a18b88fe0d0a0072aaed3200afc7"
	nftNonce     = "a37b8b59a3d4fd2a3f37076d46beb3417a44697069919ac7ba31bc0bd58240d2"
	nftDigest    = "62c9c1e463f3e03ac03e11cc1162c2ad82f5ada1c11e3c90a83ea8dd75d2e73f"
	nftSignature = "9f5b74f64734fd4b8016facc809a7ec76f7054be5f7ccef0f67df002717ef32b6fa567be5b2e31ee9f89acddfd58f61dd26497ab64468a833c843d9c0369fd5e"
)

func nftHex(s string) []byte {
	b, err := hex.DecodeString(s)
	if err != nil {
		panic(err)
	}
	return b
}

// Re-execute this test binary through the real pinned worker boundary. Record
// every request and return the high-S form of the fixture, never open a reader.
func TestMain(m *testing.M) {
	if len(os.Args) != 5 || os.Args[1] != "--evaluation-v1" {
		os.Exit(m.Run())
	}
	// A re-executed coverage build would otherwise print a warning on the
	// worker's strictly empty stderr. Keep its artifacts in the snapshot.
	if err := os.Setenv("GOCOVERDIR", os.Args[2]); err != nil {
		os.Exit(70)
	}
	if os.Args[4] != "4" {
		os.Exit(71)
	}
	path := filepath.Join(filepath.Dir(os.Args[2]), "frames")
	f, err := os.OpenFile(path, os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0600)
	if err != nil {
		os.Exit(72)
	}
	n, err := io.Copy(f, io.LimitReader(os.Stdin, 38))
	if f.Close() != nil || err != nil || n != 37 {
		os.Exit(73)
	}
	sig := nftHex(nftSignature)
	s := new(big.Int).SetBytes(sig[32:])
	s.Sub(elliptic.P256().Params().N, s).FillBytes(sig[32:])
	switch os.Args[3] {
	case "/dev/ttyNFT-short":
		sig = sig[:63]
	case "/dev/ttyNFT-zero":
		clear(sig)
	}
	os.Stdout.Write(append([]byte{0, 0, 0, 65, 1}, sig...))
	if os.Args[3] == "/dev/ttyNFT-failed" {
		os.Exit(74)
	}
	os.Exit(0)
}

func nftConfig(t *testing.T) Config {
	t.Helper()
	now := time.Unix(1800000000, 0)
	newKey := func() *ecdsa.PrivateKey {
		k, err := ecdsa.GenerateKey(elliptic.P256(), rand.Reader)
		if err != nil {
			t.Fatal(err)
		}
		return k
	}
	rootKey, hostKey := newKey(), newKey()
	root := &x509.Certificate{
		SerialNumber: big.NewInt(1), Subject: pkix.Name{CommonName: "Test root"},
		NotBefore: now.Add(-time.Hour), NotAfter: now.Add(time.Hour),
		IsCA: true, BasicConstraintsValid: true, KeyUsage: x509.KeyUsageCertSign,
	}
	host := &x509.Certificate{
		SerialNumber: big.NewInt(2), Subject: pkix.Name{CommonName: "Test host"},
		NotBefore: root.NotBefore, NotAfter: root.NotAfter, KeyUsage: x509.KeyUsageDigitalSignature,
	}
	rootDER, err := x509.CreateCertificate(rand.Reader, root, root, &rootKey.PublicKey, rootKey)
	if err != nil {
		t.Fatal(err)
	}
	hostDER, err := x509.CreateCertificate(rand.Reader, host, root, &hostKey.PublicKey, rootKey)
	if err != nil {
		t.Fatal(err)
	}
	keyDER, err := x509.MarshalECPrivateKey(hostKey)
	if err != nil {
		t.Fatal(err)
	}
	exe, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	b, err := os.ReadFile(exe)
	if err != nil {
		t.Fatal(err)
	}
	// Go may produce a group-writable test executable with umask 0002.
	// Use a private copy and enforce the real worker's permission checks.
	exe = filepath.Join(t.TempDir(), "synthetic-worker")
	if err := os.WriteFile(exe, b, 0700); err != nil {
		t.Fatal(err)
	}
	pin := sha256.Sum256(rootDER)
	return Config{
		Executable: exe, ExecutableSHA256: sha256.Sum256(b), Reader: "/dev/ttyNFT", Slot: 4,
		Now: func() time.Time { return now }, Timeout: 5 * time.Second,
		Credentials: nxpcredentials.Config{Profile: nxpcredentials.EvaluationProfile, HostRootSHA256: pin, DeviceRootSHA256: pin},
		Bundle:      nxpcredentials.Bundle{PrivateKeyDER: keyDER, HostLeafDER: hostDER, HostRootDER: rootDER, DeviceRootDER: rootDER},
	}
}

func TestNFTReaderRejectsInvalidIdentity(t *testing.T) {
	key, binding := nftHex(nftKey), nftHex(nftBinding)
	for _, tc := range []struct {
		slot         uint8
		key, binding []byte
	}{
		{0, key, binding}, {5, key, binding}, {4, key[:32], binding}, {4, make([]byte, 33), binding},
		{4, append([]byte{2}, bytes.Repeat([]byte{255}, 32)...), binding},
		{4, key, binding[:31]}, {4, key, append(binding, 0)},
	} {
		if r, err := NewNFTReader(Config{Slot: tc.slot}, tc.key, tc.binding); r != nil || !errors.Is(err, ErrConfig) {
			t.Fatal("invalid configuration accepted", err)
		}
	}
}

func TestNFTReaderSignProof(t *testing.T) {
	base := nftConfig(t)
	for _, tc := range []struct {
		name      string
		want      error
		attempted bool
	}{
		{"verified", nil, true}, {"wrong-key", ErrSignature, true},
		{"wrong-binding", ErrSignature, true}, {"wrong-nonce", ErrSignature, true},
		{"short", ErrResponse, true}, {"zero", ErrSignature, true}, {"failed", ErrWorker, true},
		{"bad-nonce", ErrIntent, false}, {"long-nonce", ErrIntent, false},
		{"cancel-before", context.Canceled, false},
		{"cancel-after", context.Canceled, true}, {"rollback", ErrIntent, false},
		{"expired", ErrCredentials, true},
	} {
		t.Run(tc.name, func(t *testing.T) {
			cfg := base
			cfg.PrivateParent = t.TempDir()
			if err := os.Chmod(cfg.PrivateParent, 0700); err != nil {
				t.Fatal(err)
			}
			ctx, cancel := context.WithCancel(t.Context())
			defer cancel()
			key, binding, nonce := nftHex(nftKey), nftHex(nftBinding), nftHex(nftNonce)
			switch tc.name {
			case "wrong-key":
				key[0] ^= 1
			case "wrong-binding":
				binding[0] ^= 1
			case "wrong-nonce":
				nonce[0] ^= 1
			case "bad-nonce":
				nonce = nonce[:31]
			case "long-nonce":
				nonce = append(nonce, 0)
			case "short", "zero", "failed":
				cfg.Reader += "-" + tc.name
			case "cancel-before":
				cancel()
			}
			calls := 0
			cfg.Now = func() time.Time {
				calls++
				now := base.Now()
				if calls == 2 && tc.name == "rollback" {
					return now.Add(-time.Second)
				}
				if calls == 3 && tc.name == "expired" {
					return now.Add(2 * time.Hour)
				}
				if calls == 3 && tc.name == "cancel-after" {
					cancel()
				}
				return now
			}
			r, err := NewNFTReader(cfg, key, binding)
			if err != nil {
				t.Fatal(err)
			}
			clear(key)
			clear(binding)
			sig, err := r.SignProof(ctx, nonce)
			if !errors.Is(err, tc.want) || (err != nil && sig != nil) {
				t.Fatalf("got %v with %d signature bytes", err, len(sig))
			}
			if err == nil && !bytes.Equal(sig, nftHex(nftSignature)) {
				t.Fatal("noncanonical signature")
			}
			if tc.attempted {
				path := filepath.Join(cfg.PrivateParent, "frames")
				frames, err := os.ReadFile(path)
				if err != nil || len(frames) != 37 {
					t.Fatal("expected exactly one worker request", err)
				}
				if tc.name == "verified" && !bytes.Equal(frames, nftHex("0000002101"+nftDigest)) {
					t.Fatal("incorrect NFT frame or digest")
				}
				if err := os.Remove(path); err != nil {
					t.Fatal(err)
				}
			}
			if files, err := os.ReadDir(cfg.PrivateParent); err != nil || len(files) != 0 {
				t.Fatal("unexpected attempt or retained credentials", err)
			}
		})
	}
}
