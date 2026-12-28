# digital-collection Specification

## Purpose

Define independently issued digital NFTs for IPI accounts and atomic sales.

The [Digital contract](../../../digital/src/lib.rs) has its own [ABI](../../../digital/schema/ipi-digital.json).
[Market tests](../../../digital/tests/market.rs) cover rollback. The [VM test](../../../tools/wasm-tests/tests/digital.rs)
checks ownership and the seller payout message. The [build guide](../../../digital/README.md#reproduce-the-build)
distinguishes these checks from Wallet's local purchase review.

## Requirements

### Requirement: Independent digital collection
The contract SHALL check the chain, reject attached funds outside purchases, restrict issuance to the minter, keep each token URI immutable, and reserve identifiers after burn. No migration, chip identity, third-party withdrawal, or forced transfer by the issuer SHALL be available.

#### Scenario: An identifier has been burned
- **WHEN** the minter tries to reissue it
- **THEN** the contract refuses the mint

### Requirement: CW721 wallet operations
The collection SHALL support owner, metadata, approval, operator and paginated token queries, transfer, receiver callbacks, expiry and revocation. An owner or a currently approved actor may transfer and send. Burn SHALL require the owner. Every ownership change SHALL clear per-item approvals and offers.

#### Scenario: A receiver rejects an NFT
- **WHEN** send invokes an unsuccessful callback
- **THEN** ownership and offers stay unchanged

#### Scenario: A wallet receives a token
- **WHEN** the transaction succeeds
- **THEN** owner_of and both owners' token lists reflect the transfer

### Requirement: Atomic sale in aipi
Only the owner SHALL list or cancel an offer with positive aipi price, a unique revision and a future expiry. Purchase SHALL match the revision and exact funds, recheck ownership and transfer the item and the full price to buyer and seller respectively in one transaction.

#### Scenario: A stale offer is presented
- **WHEN** the offer has expired, been replaced, been cancelled or the owner has changed
- **THEN** the purchase fails with no payment or change of title

#### Scenario: Payment fails
- **WHEN** the bank rejects the payment to the seller
- **THEN** the entire purchase rolls back
