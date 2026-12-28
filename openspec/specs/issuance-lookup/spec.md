# issuance-lookup Specification

## Purpose
Allow readers of a future deployment to distinguish absent, active and burned NFT identities through typed responses.

The [preview implementation](../../../contracts/ipi-nft/src/lookup.rs) and
[native tests](../../../contracts/ipi-nft/tests/lookup.rs) run under `lookup-preview`.
The [VM check](../../../tools/wasm-tests/tests/wasm.rs) exercises the
[separate preview artifact](../../../previews/issuance-lookup/README.md).
The [released reader](../../../sdk/client.ts) still uses the approved v2 deployment and `issuance`.

## Requirements

### Requirement: Lookups return typed issuance status

The lookup preview SHALL query by token ID and compressed chip key. Valid lookups SHALL return `absent`, `active` or `burned`. Active and burned results SHALL include the issuance record. Malformed inputs and storage failures SHALL remain errors.

#### Scenario: Identity is unknown

- **WHEN** a well-formed ID or compressed key has no issuance
- **THEN** the corresponding lookup returns `absent`

#### Scenario: Identity has been issued

- **WHEN** the token ID or chip key matches an issuance
- **THEN** the lookup returns the same issuance and status from either index, including after burn

#### Scenario: Identity lookup is invalid

- **WHEN** a malformed locator is supplied or an index fails to resolve
- **THEN** the lookup returns an error

### Requirement: Preview deployments identify their contract version

The preview SHALL retain the v2 binding and execution scheme and expose a distinct contract version. It SHALL build separately from the approved Pokédex v2 Wasm.

#### Scenario: A reader compares deployment identities

- **WHEN** a preview deployment is queried for its protocol
- **THEN** it reports the preview contract version and the existing v2 proof protocol
