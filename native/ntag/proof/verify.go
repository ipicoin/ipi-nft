package proof

import (
	"errors"

	"github.com/cosmos/cosmos-sdk/crypto/keys/secp256r1"
)

// VerifySignature uses the pinned SDK verifier, including SHA-256 and low-S
// enforcement. It establishes cryptographic validity only; owner, domain,
// time, action and replay checks belong to the native state transition.
func VerifySignature(compressedKey, canonicalPayload, signature []byte) error {
	if len(compressedKey) != 33 || len(signature) != 64 || len(canonicalPayload) == 0 || len(canonicalPayload) > 4096 {
		return errors.New("invalid proof bounds")
	}
	// SDK PubKey protobuf field 1 contains the compressed SEC1 key.
	wire := append([]byte{0x0a, 33}, compressedKey...)
	var key secp256r1.PubKey
	if err := key.Unmarshal(wire); err != nil {
		return errors.New("invalid P-256 public key")
	}
	if !key.VerifySignature(canonicalPayload, signature) {
		return errors.New("invalid P-256 signature")
	}
	return nil
}
