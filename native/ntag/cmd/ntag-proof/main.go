// Command ntag-proof adapts a single NFT v2 signature returned by a device.
// Input is a one-byte SEC1 key length, the key, raw R || S, and the complete
// NFT message through EOF. Successful output is exactly 64 low-S bytes.
package main

import (
	"bytes"
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/sha256"
	"encoding/binary"
	"io"
	"os"
	"regexp"

	"ipi.local/r1-native/proof"
)

const (
	proofDomain   = "IPI_NFT_PROOF_V2\x00"
	actionDomain  = "IPI_NFT_ACTION_V2\x00"
	signatureSize = 64
	maxMessage    = 4096
	maxFrame      = 1 + 65 + signatureSize + maxMessage
)

var address = regexp.MustCompile(`^ipi1[a-z0-9]{10,60}$`)

// Check the station's transfer/burn encoding. Chain ownership, sequence
// freshness and expiry are checked by the caller against current state.
func validAction(message []byte) bool {
	body, ok := bytes.CutPrefix(message, []byte(actionDomain))
	if !ok || len(body) < sha256.Size {
		return false
	}
	body = body[sha256.Size:] // binding
	var fields [3][]byte
	for i := range fields {
		if len(body) < 2 {
			return false
		}
		n := int(binary.BigEndian.Uint16(body))
		body = body[2:]
		if n > len(body) {
			return false
		}
		fields[i], body = body[:n], body[n:]
	}
	// The empty payload hash precedes two big-endian uint64 counters.
	empty := sha256.Sum256(nil)
	if len(body) != sha256.Size+16 || !bytes.Equal(body[:sha256.Size], empty[:]) ||
		!address.Match(fields[1]) {
		return false
	}
	switch string(fields[0]) {
	case "transfer":
		return address.Match(fields[2])
	case "burn":
		return len(fields[2]) == 0
	}
	return false
}

func run(in io.Reader, out io.Writer) bool {
	frame, err := io.ReadAll(io.LimitReader(in, maxFrame+1))
	if err != nil || len(frame) == 0 || len(frame) > maxFrame {
		return false
	}
	size := int(frame[0])
	if (size != 0 && size != 33 && size != 65) || len(frame) < 1+size+signatureSize {
		return false
	}
	key := frame[1 : 1+size]
	raw := frame[1+size : 1+size+signatureSize]
	message := frame[1+size+signatureSize:]
	isProof := len(message) == len(proofDomain)+2*sha256.Size && bytes.HasPrefix(message, []byte(proofDomain))
	if len(message) > maxMessage || (!isProof && (size == 0 || !validAction(message))) {
		return false
	}

	if size == 65 {
		public, err := ecdsa.ParseUncompressedPublicKey(elliptic.P256(), key)
		if err != nil {
			return false
		}
		key = elliptic.MarshalCompressed(public.Curve, public.X, public.Y)
	}
	sig, err := proof.NormalizeDeviceSignature(proof.DeviceRawP256V1, raw)
	if err != nil {
		return false
	}
	// Keyless enrollment recovery only normalizes candidate signatures.
	// The station must recover and independently confirm the object key.
	if size != 0 && proof.VerifySignature(key, message, sig) != nil {
		return false
	}
	n, err := out.Write(sig)
	return err == nil && n == signatureSize
}

func main() {
	if len(os.Args) != 1 || !run(os.Stdin, os.Stdout) {
		os.Exit(1)
	}
}
