# Proposal

## Why

The deployment guide sends a collection manifest to the factory. The customer now opens it in NFT Studio after receiving a prepared chip.

## What Changes

- Distinguish the verified deployment file from the private writer handoff.
- Identify NFT Studio as the reader and exporter of unsigned mints.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `hardware-boundary` distinguishes the two applications from hardware qualification.
- `metadata-cli` identifies the consumer of the existing NTAG manifest.
- `build-release` names the recipient of the pinned v2 artifact.

## Impact

Documentation and specification labels only. The CLI command, SDK, proof protocol, Wasm, contracts and release records stay unchanged.
