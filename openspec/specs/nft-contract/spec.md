# nft-contract Specification

## Purpose
Define the existing on-chain issuance and ownership guarantees of an IPI NFT collection.

The [contract](../../../contracts/ipi-nft/src/contract.rs) applies the
[message definitions](../../../contracts/ipi-nft/src/msg.rs) to [collection state](../../../contracts/ipi-nft/src/state.rs).
Use the [ABI](../../../schema/ipi-nft.json), [native tests](../../../contracts/ipi-nft/tests/contract.rs)
and [optimized Wasm tests](../../../tools/wasm-tests/tests/wasm.rs) to check on-chain behavior.
Local CLI handoffs and reader observations do not update this state.

## Requirements

### Requirement: Collection initialization is bound to the expected chain
The contract SHALL reject initialization on a chain other than the configured expected chain and SHALL reject execution when the stored chain ID differs from the executing chain. Collection fields and the minter address MUST pass validation before initialization succeeds.

#### Scenario: Unexpected chain
- **WHEN** a collection is instantiated with an expected chain ID different from the environment
- **THEN** initialization fails without creating a usable collection

### Requirement: Minting requires issuer authority and a bound chip proof
The contract SHALL mint only for its current authorized minter with a valid canonical chip signature bound to the chain, collection, token ID, metadata URI, metadata hash, issuer and initial owner.

#### Scenario: Authorized mint
- **WHEN** the minter submits valid fields and a matching chip proof for an unused identity
- **THEN** the NFT belongs to the specified initial owner and the issuance records its immutable binding

#### Scenario: Redirected or unauthorized mint
- **WHEN** another sender mints or any committed field differs from the signed proof
- **THEN** minting fails and creates no issuance

### Requirement: Identity and metadata commitments are permanent
The contract SHALL keep the chip key, token URI and metadata hash immutable after minting. Token IDs and compressed chip public keys MUST each be unique within the collection, including after burning.

#### Scenario: Burned identity is reused
- **WHEN** a caller attempts to mint with a previously issued token ID or chip key after its NFT was burned
- **THEN** minting fails and the original issuance tombstone remains queryable

#### Scenario: Metadata replacement is attempted
- **WHEN** a caller submits an execution message that would replace a token URI, metadata hash or chip key
- **THEN** the message is rejected by the contract interface

### Requirement: Ownership actions follow CW721 authorization
The contract SHALL require the current NFT owner as sender and a valid P256 action proof for transfer, send and burn. Approvals SHALL NOT substitute for the owner. CW721 queries and receiver callbacks remain available. A reader or mint proof MUST NOT authorize ownership actions.

#### Scenario: Receiver rejects a transfer
- **WHEN** an authorized owner invokes a receiver that rejects its NFT callback
- **THEN** the send transaction rolls back, including ownership and authorization sequence

#### Scenario: Expired approval is used
- **WHEN** an account attempts a transfer using an expired approval
- **THEN** the transfer fails

#### Scenario: Operator has a valid proof
- **WHEN** an approved operator submits a valid chip action proof
- **THEN** execution fails because the sender is not the owner

### Requirement: Minter changes require an ownership handover
Minter rotation SHALL use a proposed owner and recipient acceptance. Renouncing minter ownership SHALL disable further issuance.

#### Scenario: Proposed minter has not accepted
- **WHEN** a proposed recipient attempts to mint before accepting ownership
- **THEN** it has no minter authority

### Requirement: Execution exposes a restricted nonpayable interface
Initialization and execution SHALL reject attached funds. The execute interface MUST NOT expose metadata replacement, arbitrary extension execution or fund withdrawal, and the contract MUST NOT provide a migration entry point.

#### Scenario: Funds are attached
- **WHEN** an initialization or NFT execution includes coins
- **THEN** the call fails

### Requirement: Chip verification queries report mathematical validity
The contract SHALL expose protocol, issuance, chip lookup and signature-verification queries alongside CW721 queries. Signature verification SHALL reject malformed lengths and SHALL report a burned issuance as invalid. A verification query MUST NOT be represented as enforcing nonce freshness.

#### Scenario: Proof for a burned NFT
- **WHEN** a valid historical signature is queried after its NFT was burned
- **THEN** verification returns an invalid result with the burned state

### Requirement: Ownership proofs cannot be replayed
Every successful transfer, send or burn SHALL increment a persistent uint64 sequence. Authorization SHALL bind the immutable NFT binding, current owner, action, target, callback payload hash, sequence and expiry height. Execution SHALL require the exact sequence and a future expiry within 1000 blocks. No recovery or key replacement route SHALL bypass authorization.

#### Scenario: Owner returns
- **WHEN** an NFT transfers from A to B and back to A
- **THEN** an unused proof from A's earlier ownership fails

#### Scenario: Failed action
- **WHEN** authorization or a receiver callback fails
- **THEN** ownership and sequence remain unchanged
