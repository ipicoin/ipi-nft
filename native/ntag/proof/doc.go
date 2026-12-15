// Package proof verifies the versioned native R1 signed-intent wire contract.
// Canonical parsing, operation binding and signature verification do not by
// themselves establish current ownership, consume a nonce or execute a payment;
// those responsibilities belong to the durable native keeper.
package proof
