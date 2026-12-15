package proof

func VerifyIntent(key, payload, signature []byte, e Expected, now int64) (Challenge, error) {
	c, err := ValidateUnsignedIntent(key, payload, e, now)
	if err != nil {
		return c, err
	}
	if err = VerifySignature(key, payload, signature); err != nil {
		return c, err
	}
	return c, nil
}
