# Harden the v2 handoff

## Why

The released v2 Wasm is already used for immutable deployments. Operators need a reproducible handoff to physical stations and clients need an optional lookup result whose meaning survives changes in node error formatting.

## What Changes

- Retain the released v2 artifact and ABI, with a release check against the exact pinned payload.
- Export a versioned Pokédex deployment manifest from the approved NTAG profile after verifying the deployment and minter.
- Make the action CLI accept the full bounded callback size and keep its output unsigned.
- Add an opt-in contract preview with typed active, burned and absent lookups.
- Document reader, custody and runtime compatibility requirements.

## Capabilities

### New Capabilities

- `issuance-lookup` provides a typed lookup for future deployments.

### Modified Capabilities

- `build-release` verifies artifact identity during release validation.
- `metadata-cli` exports profile identity and aligns callback size with the SDK.

## Impact

The existing v2 deployment manifest fields, proof bytes, optimized artifact and deployed ABI are preserved. The preview identifies a distinct contract version and needs its own deployment. The SDK and CLI continue supporting the existing release.
