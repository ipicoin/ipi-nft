# Proposal

## Why

Collection creation still selects an obsolete network when an operator omits the chain ID. An NFT sent to its own collection could become permanently inaccessible.

## What Changes

- **BREAKING** Require an explicit chain ID for unsigned collection messages.
- Reject self-collection destinations and invalid receiver formats in v2 tooling before requesting a signature.
- Exercise the owner index and bounded action authorization on the existing contract.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `metadata-cli` requires explicit networks and checked NFT destinations.

## Impact

SDK and CLI callers must select an intended deployment and receiver. Keep the existing chip ABI, Wasm checksum and signed vectors for previously issued items.
