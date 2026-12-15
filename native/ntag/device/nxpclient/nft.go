package nxpclient

import (
	"bytes"
	"context"
	"crypto/elliptic"
	"errors"
	"time"

	"ipi.local/r1-native/proof"
)

// NFTReader uses the authenticated evaluation worker for one configured
// ipi-nft-chip-v2 identity. Its only variable input is a reader challenge.
type NFTReader struct {
	cfg     Config
	key     [33]byte
	binding [32]byte
}

// NewNFTReader snapshots a trusted compressed P-256 key and binding hash.
// Configure slot 4 explicitly and keep the worker credentials immutable.
func NewNFTReader(cfg Config, compressedKey, bindingHash []byte) (*NFTReader, error) {
	if cfg.Slot != 4 || len(compressedKey) != 33 || len(bindingHash) != 32 {
		return nil, ErrConfig
	}
	if x, _ := elliptic.UnmarshalCompressed(elliptic.P256(), compressedKey); x == nil {
		return nil, ErrConfig
	}
	return &NFTReader{cfg: cfg, key: [33]byte(compressedKey), binding: [32]byte(bindingHash)}, nil
}

// SignProof makes one attempt and returns a verified low-S compact signature.
// The caller supplies a fresh single-use nonce, enforces challenge expiry and
// rechecks collection state. A failed operation must not be retried automatically.
func (r *NFTReader) SignProof(ctx context.Context, nonce []byte) ([]byte, error) {
	if r == nil || r.cfg.Slot != 4 || ctx == nil {
		return nil, ErrConfig
	}
	if len(nonce) != 32 {
		return nil, ErrIntent
	}
	if err := ctx.Err(); err != nil {
		return nil, err
	}

	// Both the worker client and VerifySignature hash this preimage once.
	message := append([]byte("IPI_NFT_PROOF_V2\x00"), r.binding[:]...)
	message = append(message, nonce...)
	req := Request{Key: r.key[:], Payload: message}
	signature, err := signValidated(ctx, r.cfg, req, nil,
		func(key, payload []byte, _ time.Time) error {
			if !bytes.Equal(key, r.key[:]) || !bytes.Equal(payload, message) {
				return ErrIntent
			}
			return nil
		},
		func(key, payload, raw []byte, _ time.Time) ([]byte, error) {
			canonical, err := proof.NormalizeDeviceSignature(proof.DeviceRawP256V1, raw)
			if err != nil || proof.VerifySignature(key, payload, canonical) != nil {
				return nil, ErrSignature
			}
			return canonical, nil
		})
	// Cancellation may race successful verification or credential cleanup.
	if canceled := ctx.Err(); canceled != nil {
		return nil, errors.Join(err, canceled)
	}
	return signature, err
}
