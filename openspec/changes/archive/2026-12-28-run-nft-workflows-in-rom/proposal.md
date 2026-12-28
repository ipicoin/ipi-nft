# Proposal

## Why

The reader and station each decide which pinned deployments and proof exchanges to trust. ROM currently records only CLI handoffs and observed heights.

## What Changes

Require local ROM decisions for reader identity checks and unsigned command planning. Keep parsing, protocol bytes, transport and cryptography in the SDK.

## Capabilities

### New Capabilities

### Modified Capabilities

- `reader-authentication` requires a ROM reader decision before accepting node and chip evidence.
- `metadata-cli` requires ROM command plans and transaction decisions.

## Impact

The SDK and CLI need the local ROM host even without a persistent journal. No change to proof bytes, contract ABI, deployment or hardware.
