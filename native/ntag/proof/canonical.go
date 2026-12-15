package proof

import (
	"bytes"
	"encoding/json"
	"errors"
)

// Native identifiers are ASCII to avoid divergent cross-runtime JSON escaping.
// The original general-purpose reader may accept broader strings; this native
// profile deliberately rejects them before interpreting or executing operations.
func validText(s string) bool {
	if len(s) == 0 || len(s) > 128 {
		return false
	}
	for _, r := range s {
		if r < 32 || r > 126 {
			return false
		}
	}
	return true
}

func ParseChallenge(payload []byte) (Challenge, error) {
	var c Challenge
	if len(payload) == 0 || len(payload) > 4096 {
		return c, errors.New("invalid proof bounds")
	}
	d := json.NewDecoder(bytes.NewReader(payload))
	d.DisallowUnknownFields()
	if err := d.Decode(&c); err != nil {
		return c, errors.New("invalid challenge encoding")
	}
	if c.Domain != "ipi.chip.auth" || c.Version != 1 || c.Algorithm != Algorithm {
		return c, errors.New("unsupported proof protocol")
	}
	for _, v := range []string{c.ChainID, c.Action, c.ChipID, c.KeyID, c.Owner, c.Recipient, c.Denom, c.Amount, c.Fee, c.Nonce} {
		if !validText(v) {
			return c, errors.New("invalid challenge field")
		}
	}
	if !lowerHex64.MatchString(c.KeyID) || !lowerHex64.MatchString(c.Nonce) || !integer.MatchString(c.Amount) || !integer.MatchString(c.Fee) {
		return c, errors.New("invalid challenge scalar")
	}
	if c.IssuedAt < 0 || c.ExpiresAt > maxSafeInteger || c.ExpiresAt <= c.IssuedAt || c.ExpiresAt-c.IssuedAt > 120000 {
		return c, errors.New("invalid expiry window")
	}
	var b bytes.Buffer
	encoder := json.NewEncoder(&b)
	encoder.SetEscapeHTML(false)
	if err := encoder.Encode(c); err != nil {
		return c, err
	}
	canonical := bytes.TrimSuffix(b.Bytes(), []byte{'\n'})
	// Exact canonical bytes also reject duplicate, missing and reordered fields,
	// alternative number/string representations and trailing data.
	if !bytes.Equal(payload, canonical) {
		return c, errors.New("noncanonical challenge")
	}
	return c, nil
}
