# Proposal

## Why

The CLI verifies the NTAG profile and minter on export, then discards them when checking the same file. A reader can also accept a change to the original issuer or first owner across a card exchange.

## What Changes

- Recheck exported profile fields and the expected minter during deployment verification.
- Check immutable issuance fields after authentication and close rejected REST responses promptly.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `metadata-cli` enforces the recorded identity of a versioned NTAG export on reuse.
- `reader-authentication` checks immutable mint parties and handles rejected REST responses.

## Impact

The SDK and CLI retain their public types, message formats and five-field deployment support. No change to the contract, ABI, Wasm, chain deployment or hardware.
