package proof

import (
	"crypto/elliptic"
	"crypto/sha256"
	"encoding/hex"
	"errors"
)

// ValidateUnsignedIntent checks the operational key, canonical payload, expected
// operation and caller-supplied trusted time before device signing. It does not
// establish a signature, consent, manufacturer identity or on-chain freshness.
// Call VerifyDeviceIntent with fresh time after signing before using the result.
func ValidateUnsignedIntent(key, payload []byte, e Expected, now int64) (Challenge, error) {
	c, err := ParseChallenge(payload)
	if err != nil {
		return c, err
	}
	if x, _ := elliptic.UnmarshalCompressed(elliptic.P256(), key); x == nil {
		return c, errors.New("invalid P-256 public key")
	}
	digest := sha256.Sum256(key)
	if c.KeyID != hex.EncodeToString(digest[:]) {
		return c, errors.New("chip key mismatch")
	}
	if c.ChainID != e.ChainID || c.Action != e.Action || c.ChipID != e.ChipID || c.Owner != e.Owner || c.Recipient != e.Recipient || c.Denom != e.Denom || c.Amount != e.Amount || c.Fee != e.Fee {
		return c, errors.New("operation binding mismatch")
	}
	if now < c.IssuedAt || now > c.ExpiresAt {
		return c, errors.New("expired or future proof")
	}
	return c, nil
}
