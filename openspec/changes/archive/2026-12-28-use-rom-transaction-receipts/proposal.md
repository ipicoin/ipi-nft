# Proposal

## Why

Operators need to repeat an interrupted NFT handoff without accidentally changing the authorized message or reporting two heights for the same transaction. The CLI currently validates files and node replies independently on each run.

## What Changes

- Use local ROM Resources to bind prepared mint and ownership requests to their proof commitments and unsigned outputs.
- Store successful transaction observations under the chain and transaction hash. Recheck the node on every live verification.
- **BREAKING** The affected commands require the IPI ROM host. Keep unsigned JSON and explicit file outputs compatible.

## Capabilities

### New Capabilities

### Modified Capabilities

- `metadata-cli` adds replay and conflict checks for local message preparation and successful transaction observations.

## Impact

The CLI uses the workspace Node adapter and a Rust module consumed by the local ROM host. The SDK's wire encodings, Wasm contract, artifacts and card protocol stay unchanged.
