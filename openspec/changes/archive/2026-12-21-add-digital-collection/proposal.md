# Proposal

## Why

Wallet users want transferable digital items and atomic purchases without access to a physical tag. Existing issued cards require their original hardware and address.

## What Changes

- Build a separate IPI Digital CW721 with immutable token URIs and non-reusable IDs.
- Let a seller offer an item at a fixed price in aipi. Couple title transfer to payment.
- Leave the physical collection, code pins and custody guarantees intact.

## Capabilities

### New Capabilities

- `digital-collection` covers digital issuance, wallet queries, transfers and fixed-price sales.

### Modified Capabilities

None.

## Impact

An independent Cargo workspace, release artifact, manifest and wallet profile isolate digital transactions. No chip protocol or physical ABI changes.
