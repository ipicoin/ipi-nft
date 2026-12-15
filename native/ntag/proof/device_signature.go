package proof

import (
	"bytes"
	"crypto/elliptic"
	"encoding/asn1"
	"errors"
	"math/big"
)

// DeviceSignatureEncoding is an explicit reader-side encoding contract, not a
// hardware attestation profile or a change to the consensus proof schema.
type DeviceSignatureEncoding string

const (
	DeviceRawP256V1 DeviceSignatureEncoding = "p256-raw64-v1"
	DeviceDERP256V1 DeviceSignatureEncoding = "p256-der-v1"
)

// VerifyDeviceIntent returns wire-ready bytes only after encoding adaptation
// and the existing key/payment/time checks. It does not establish manufacturer
// authenticity, wallet authority, reader consent or on-chain nonce freshness.
func VerifyDeviceIntent(key, payload, signature []byte, encoding DeviceSignatureEncoding, expected Expected, now int64) ([]byte, error) {
	canonical, err := NormalizeDeviceSignature(encoding, signature)
	if err != nil {
		return nil, err
	}
	if _, err := VerifyIntent(key, payload, canonical, expected, now); err != nil {
		return nil, err
	}
	return canonical, nil
}

// NormalizeDeviceSignature adapts documented raw/DER ECDSA output to the
// existing low-S NIST P-256 wire contract. It does not verify key ownership,
// manufacturer authenticity or the signed payload. VerifyIntent remains
// mandatory before accepting the result; native consensus verification is
// unchanged and still rejects high-S input.
func NormalizeDeviceSignature(encoding DeviceSignatureEncoding, input []byte) ([]byte, error) {
	var r, s *big.Int
	switch encoding {
	case DeviceRawP256V1:
		if len(input) != 64 {
			return nil, errors.New("invalid raw device signature length")
		}
		r, s = new(big.Int).SetBytes(input[:32]), new(big.Int).SetBytes(input[32:])
	case DeviceDERP256V1:
		if len(input) < 8 || len(input) > 72 {
			return nil, errors.New("invalid DER device signature length")
		}
		var signature struct{ R, S *big.Int }
		rest, err := asn1.Unmarshal(input, &signature)
		if err != nil || len(rest) != 0 || signature.R == nil || signature.S == nil {
			return nil, errors.New("invalid DER device signature")
		}
		canonical, err := asn1.Marshal(signature)
		if err != nil || !bytes.Equal(canonical, input) {
			return nil, errors.New("noncanonical DER device signature")
		}
		r, s = signature.R, signature.S
	default:
		return nil, errors.New("unsupported device signature encoding")
	}
	order := elliptic.P256().Params().N
	if r.Sign() <= 0 || s.Sign() <= 0 || r.Cmp(order) >= 0 || s.Cmp(order) >= 0 {
		return nil, errors.New("device signature scalar out of range")
	}
	if s.Cmp(new(big.Int).Rsh(new(big.Int).Set(order), 1)) > 0 {
		s.Sub(order, s)
	}
	result := make([]byte, 64)
	r.FillBytes(result[:32])
	s.FillBytes(result[32:])
	return result, nil
}
