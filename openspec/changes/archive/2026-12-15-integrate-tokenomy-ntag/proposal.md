# Proposal

## Why

The NFT station needs the existing Tokenomy implementation of NXP NTAG X DNA signing and signature handling. The source repository must remain unchanged.

## What Changes

Import a pinned subset of the original native code into NFT. Use its device proof adapter for NFC results and expose a fixed-purpose NFT proof operation with the authenticated NXP transport for evaluation. Keep provisioning and public NFC in the station.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `hardware-boundary` covers the new native evaluation adapter and source checks.

## Impact

Linux native builds use Go. The authenticated worker additionally requires the pinned NXP middleware. Existing v2 signatures, Rust contract, schema, TypeScript APIs and unsigned CLI stay compatible.
