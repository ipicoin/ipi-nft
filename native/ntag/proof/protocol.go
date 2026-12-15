package proof

import "regexp"

const Algorithm = "ecdsa-p256-sha256-p1363-low-s"
const maxSafeInteger int64 = 9007199254740991

// Field order is part of the existing Node emulator's signed wire format.
type Challenge struct {
	Domain    string `json:"domain"`
	Version   uint32 `json:"version"`
	Algorithm string `json:"algorithm"`
	ChainID   string `json:"chainId"`
	Action    string `json:"action"`
	ChipID    string `json:"chipId"`
	KeyID     string `json:"keyId"`
	Owner     string `json:"owner"`
	Recipient string `json:"recipient"`
	Denom     string `json:"denom"`
	Amount    string `json:"amount"`
	Fee       string `json:"fee"`
	Nonce     string `json:"nonce"`
	IssuedAt  int64  `json:"issuedAt"`
	ExpiresAt int64  `json:"expiresAt"`
}

type Expected struct{ ChainID, Action, ChipID, Owner, Recipient, Denom, Amount, Fee string }

var lowerHex64 = regexp.MustCompile(`^[0-9a-f]{64}$`)
var integer = regexp.MustCompile(`^(0|[1-9][0-9]{0,77})$`)
