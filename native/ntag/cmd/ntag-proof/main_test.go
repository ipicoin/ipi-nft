package main

import (
	"bytes"
	"crypto/elliptic"
	"crypto/sha256"
	"encoding/binary"
	"encoding/hex"
	"encoding/json"
	"io"
	"math/big"
	"os"
	"strconv"
	"testing"
	"testing/iotest"
)

type vectors struct {
	Protocol, PublicKey, BindingSha256, Issuer string
	MessageHex, SignatureCompact, SignatureDer string
	ActionMessageHex, ActionSignatureCompact   string
	Lifecycle                                  struct {
		Burn struct {
			Sequence      string
			ExpiresHeight string `json:"expires_height"`
			Signature     []byte
		}
	}
}

func loadVectors(t *testing.T) vectors {
	t.Helper()
	data, err := os.ReadFile("../../../../protocol/vectors.json")
	if err != nil {
		t.Fatal(err)
	}
	var v vectors
	if err := json.Unmarshal(data, &v); err != nil || v.Protocol != "ipi-nft-chip-v2" {
		t.Fatal("invalid NFT vectors", err)
	}
	return v
}

func decode(t *testing.T, value string) []byte {
	t.Helper()
	b, err := hex.DecodeString(value)
	if err != nil {
		t.Fatal(err)
	}
	return b
}

func frame(key, sig, message []byte) []byte {
	return bytes.Join([][]byte{{byte(len(key))}, key, sig, message}, nil)
}

func highS(sig []byte) []byte {
	high := bytes.Clone(sig)
	s := new(big.Int).SetBytes(sig[32:])
	s.Sub(elliptic.P256().Params().N, s).FillBytes(high[32:])
	return high
}

func TestStationVectors(t *testing.T) {
	v := loadVectors(t)
	key := decode(t, v.PublicKey)
	x, y := elliptic.UnmarshalCompressed(elliptic.P256(), key)
	uncompressed := elliptic.Marshal(elliptic.P256(), x, y)
	message, sig := decode(t, v.MessageHex), decode(t, v.SignatureCompact)
	transfer, transferSig := decode(t, v.ActionMessageHex), decode(t, v.ActionSignatureCompact)

	// The lifecycle fixture transfers to the issuer before the issuer burns.
	burn := append([]byte("IPI_NFT_ACTION_V2\x00"), decode(t, v.BindingSha256)...)
	for _, field := range []string{"burn", v.Issuer, ""} {
		burn = binary.BigEndian.AppendUint16(burn, uint16(len(field)))
		burn = append(burn, field...)
	}
	empty := sha256.Sum256(nil)
	burn = append(burn, empty[:]...)
	for _, counter := range []string{v.Lifecycle.Burn.Sequence, v.Lifecycle.Burn.ExpiresHeight} {
		n, err := strconv.ParseUint(counter, 10, 64)
		if err != nil {
			t.Fatal(err)
		}
		burn = binary.BigEndian.AppendUint64(burn, n)
	}

	for _, test := range []struct {
		name              string
		key, sig, message []byte
	}{
		{"proof", key, sig, message},
		{"uncompressed", uncompressed, sig, message},
		{"recovery", nil, sig, message},
		{"transfer", uncompressed, transferSig, transfer},
		{"burn", key, v.Lifecycle.Burn.Signature, burn},
	} {
		t.Run(test.name, func(t *testing.T) {
			for _, raw := range [][]byte{test.sig, highS(test.sig)} {
				var out bytes.Buffer
				input := iotest.OneByteReader(bytes.NewReader(frame(test.key, raw, test.message)))
				if !run(input, &out) || !bytes.Equal(out.Bytes(), test.sig) || out.Len() != 64 {
					t.Fatal("expected exactly one canonical signature")
				}
			}
		})
	}
}

func TestRejectWithoutOutput(t *testing.T) {
	v := loadVectors(t)
	key, sig := decode(t, v.PublicKey), decode(t, v.SignatureCompact)
	message := decode(t, v.MessageHex)
	valid := frame(key, sig, message)
	wrongKey := bytes.Clone(key)
	wrongKey[0] ^= 1
	otherNonce := bytes.Clone(message)
	otherNonce[len(message)-1] ^= 1
	digest := sha256.Sum256(message)
	badDomain := bytes.Clone(message)
	badDomain[len(proofDomain)-1] = 'X'
	offCurve := make([]byte, 65)
	offCurve[0] = 4
	for name, input := range map[string][]byte{
		"empty":                  nil,
		"truncated key":          valid[:20],
		"truncated signature":    valid[:1+len(key)+63],
		"unsupported length":     frame(key[1:], sig, message),
		"invalid compressed key": frame(make([]byte, 33), sig, message),
		"off curve":              frame(offCurve, sig, message),
		"wrong key":              frame(wrongKey, sig, message),
		"wrong nonce":            frame(key, sig, otherNonce),
		"zero scalars":           frame(nil, make([]byte, 64), message),
		"scalar overflow":        frame(nil, bytes.Repeat([]byte{0xff}, 64), message),
		"DER":                    frame(key, decode(t, v.SignatureDer), message),
		"prehashed":              frame(nil, sig, digest[:]),
		"foreign domain":         frame(nil, sig, badDomain),
		"short proof":            frame(nil, sig, message[:80]),
		"trailing data":          frame(nil, sig, append(message, 0)),
		"keyless action":         frame(nil, decode(t, v.ActionSignatureCompact), decode(t, v.ActionMessageHex)),
		"oversize":               frame(offCurve, sig, make([]byte, maxMessage+1)),
	} {
		t.Run(name, func(t *testing.T) {
			var out bytes.Buffer
			if run(bytes.NewReader(input), &out) || out.Len() != 0 {
				t.Fatal("accepted invalid request or emitted bytes")
			}
		})
	}
	var out bytes.Buffer
	if run(io.MultiReader(bytes.NewReader(valid), iotest.ErrReader(io.ErrUnexpectedEOF)), &out) || out.Len() != 0 {
		t.Fatal("accepted a read error instead of EOF")
	}
}

func TestActionFraming(t *testing.T) {
	v := loadVectors(t)
	transfer := decode(t, v.ActionMessageHex)
	for n := range transfer {
		if validAction(transfer[:n]) {
			t.Fatalf("accepted truncation at byte %d", n)
		}
	}
	for name, bad := range map[string][]byte{
		"unknown action":     bytes.Replace(transfer, []byte("transfer"), []byte("withdraw"), 1),
		"bad owner":          bytes.Replace(transfer, []byte("ipi1"), []byte("IPI1"), 1),
		"bad recipient":      bytes.Replace(transfer, []byte(v.Issuer), bytes.Repeat([]byte{'x'}, len(v.Issuer)), 1),
		"burn with target":   bytes.Replace(transfer, []byte("\x00\x08transfer"), []byte("\x00\x04burn"), 1),
		"oversize field":     bytes.Replace(transfer, []byte("\x00\x08transfer"), []byte("\xff\xfftransfer"), 1),
		"extra counter byte": append(bytes.Clone(transfer), 0),
	} {
		if validAction(bad) {
			t.Errorf("accepted %s", name)
		}
	}
	transfer[len(transfer)-48] ^= 1
	if validAction(transfer) {
		t.Fatal("accepted a nonempty payload commitment")
	}
}

// The ecosystem tests separately reconstruct these messages from Tokenomy
// run-08 and compare the receipt hashes against the original Git checkout.
func TestTokenomyObjectReceipts(t *testing.T) {
	data, err := os.ReadFile("testdata/tokenomy-run-08.json")
	if err != nil {
		t.Fatal(err)
	}
	var receipts map[string]struct {
		Key    []byte `json:"public_key"`
		Proofs map[string]struct{ Preimage, Signature []byte }
	}
	if err := json.Unmarshal(data, &receipts); err != nil {
		t.Fatal(err)
	}
	for _, account := range []string{"cosmos-secp256k1", "cosmos-secp256r1"} {
		r := receipts[account]
		for _, action := range []string{"mint", "reader", "transfer"} {
			t.Run(account+"/"+action, func(t *testing.T) {
				p := r.Proofs[action]
				frame := bytes.Join([][]byte{{33}, r.Key, p.Signature, p.Preimage}, nil)
				var out bytes.Buffer
				if !run(bytes.NewReader(frame), &out) || !bytes.Equal(out.Bytes(), p.Signature) {
					t.Fatal("invalid Tokenomy NFT signature")
				}
				frame[len(frame)-1] ^= 1
				out.Reset()
				if run(bytes.NewReader(frame), &out) || out.Len() != 0 {
					t.Fatal("accepted altered NFT message")
				}
			})
		}
	}
}
