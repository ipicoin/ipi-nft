package nxpcredentials

import (
	"bytes"
	"crypto/ecdsa"
	"crypto/elliptic"
	"crypto/sha256"
	"crypto/x509"
	"encoding/asn1"
	"errors"
	"time"
)

func validatedFiles(cfg Config, bundle Bundle, now time.Time) (map[string][]byte, error) {
	if cfg.Profile != EvaluationProfile || now.IsZero() || cfg.HostRootSHA256 == ([32]byte{}) || cfg.DeviceRootSHA256 == ([32]byte{}) {
		return nil, errors.New("unsupported profile, time or trust")
	}
	if len(bundle.PrivateKeyDER) == 0 || len(bundle.PrivateKeyDER) > 200 || len(bundle.HostIntermediatesDER) > 2 {
		return nil, errors.New("credential bounds")
	}
	keyDER := bytes.Clone(bundle.PrivateKeyDER)
	certs := [][]byte{bundle.HostLeafDER, bundle.HostRootDER, bundle.DeviceRootDER}
	certs = append(certs, bundle.HostIntermediatesDER...)
	for i, der := range certs {
		if len(der) == 0 || len(der) > 1024 {
			return nil, errors.New("certificate bounds")
		}
		certs[i] = bytes.Clone(der)
	}
	if sha256.Sum256(certs[1]) != cfg.HostRootSHA256 || sha256.Sum256(certs[2]) != cfg.DeviceRootSHA256 {
		return nil, errors.New("trust pin mismatch")
	}
	if !exactDER(keyDER) {
		return nil, errors.New("invalid key DER")
	}
	key, err := x509.ParseECPrivateKey(keyDER)
	if err != nil || key.Curve != elliptic.P256() {
		return nil, errors.New("invalid NIST host key")
	}
	canonical, err := x509.MarshalECPrivateKey(key)
	if err != nil || !bytes.Equal(canonical, keyDER) {
		return nil, errors.New("noncanonical or inconsistent SEC1 key")
	}
	parsed := make([]*x509.Certificate, len(certs))
	for i, der := range certs {
		if !exactDER(der) {
			return nil, errors.New("invalid certificate DER")
		}
		c, e := x509.ParseCertificate(der)
		if e != nil {
			return nil, errors.New("invalid certificate")
		}
		pub, ok := c.PublicKey.(*ecdsa.PublicKey)
		if !ok || pub.Curve != elliptic.P256() || len(c.UnhandledCriticalExtensions) != 0 || now.Before(c.NotBefore) || now.After(c.NotAfter) {
			return nil, errors.New("unsupported or expired certificate")
		}
		switch c.SignatureAlgorithm {
		case x509.ECDSAWithSHA256, x509.ECDSAWithSHA384, x509.ECDSAWithSHA512:
		default:
			return nil, errors.New("unsupported certificate signature")
		}
		parsed[i] = c
	}
	leaf, hostRoot, deviceRoot := parsed[0], parsed[1], parsed[2]
	if leaf.IsCA || leaf.KeyUsage&x509.KeyUsageDigitalSignature == 0 || !key.PublicKey.Equal(leaf.PublicKey) {
		return nil, errors.New("host key or leaf role mismatch")
	}
	for _, root := range []*x509.Certificate{hostRoot, deviceRoot} {
		if !root.IsCA || !root.BasicConstraintsValid || root.KeyUsage&x509.KeyUsageCertSign == 0 || !bytes.Equal(root.RawIssuer, root.RawSubject) || root.CheckSignatureFrom(root) != nil {
			return nil, errors.New("invalid explicit CA root")
		}
	}
	roots, intermediates := x509.NewCertPool(), x509.NewCertPool()
	roots.AddCert(hostRoot)
	expected := []*x509.Certificate{leaf}
	for _, c := range parsed[3:] {
		if !c.IsCA || !c.BasicConstraintsValid || c.KeyUsage&x509.KeyUsageCertSign == 0 {
			return nil, errors.New("invalid parent CA")
		}
		intermediates.AddCert(c)
		expected = append(expected, c)
	}
	expected = append(expected, hostRoot)
	chains, err := leaf.Verify(x509.VerifyOptions{Roots: roots, Intermediates: intermediates, CurrentTime: now, KeyUsages: []x509.ExtKeyUsage{x509.ExtKeyUsageAny}})
	if err != nil {
		return nil, errors.New("untrusted host chain")
	}
	matched := false
	for _, chain := range chains {
		if len(chain) != len(expected) {
			continue
		}
		same := true
		for i, c := range chain {
			if !bytes.Equal(c.Raw, expected[i].Raw) {
				same = false
				break
			}
		}
		if same {
			matched = true
			break
		}
	}
	if !matched {
		return nil, errors.New("unordered or unused host parents")
	}
	files := map[string][]byte{"host_leaf_keypair.der": keyDER, "host_leaf_certificate.der": certs[0], "device_root_certificate.der": certs[2]}
	names := []string{"host_p1_certificate.der", "host_p2_certificate.der"}
	for i, der := range certs[3:] {
		files[names[i]] = der
	}
	return files, nil
}

func exactDER(der []byte) bool {
	var raw asn1.RawValue
	rest, err := asn1.Unmarshal(der, &raw)
	return err == nil && len(rest) == 0
}
