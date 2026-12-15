# Spec Delta

## ADDED Requirements

### Requirement: NFT imports the Tokenomy NTAG implementation

The NFT native adapter SHALL use pinned, byte-identical Tokenomy sources for authenticated NXP signing and P-256 device signature handling. Builds SHALL verify the imported source digests. The upstream checkout MUST remain unchanged. Evidence lives in `native/ntag/` and its Go tests.

#### Scenario: An imported file changes

- **WHEN** a pinned file differs from its manifest
- **THEN** the checked build fails before it produces an adapter

#### Scenario: A station receives a raw signature

- **WHEN** the station supplies a known object key and NFT v2 message
- **THEN** the adapter normalizes a valid raw signature and rejects invalid scalars or a signature for a different key or message

### Requirement: Authenticated NFT proof evaluation has a fixed purpose

The NXP evaluation operation SHALL bind a configured NFT key and binding to one v2 challenge in slot 4, honor cancellation and reject an unverified result. It MUST NOT expose an arbitrary digest, authorize a payment, retry a failed signing attempt or silently change transports. The reader remains responsible for fresh single-use challenges and checking chain state.

#### Scenario: The reader supplies a challenge

- **WHEN** an evaluation request reaches the authenticated worker
- **THEN** its input is the SHA-256 digest of the NFT v2 proof message and only a verified canonical signature can be returned

#### Scenario: The authenticated session fails

- **WHEN** the worker fails or returns a malformed response
- **THEN** the caller receives no signature and the adapter does not retry

## MODIFIED Requirements

### Requirement: Shipped software and pending hardware are distinguished
Project documentation SHALL identify the contract, SDK, CLI and native NTAG evaluation code as available. It MUST distinguish these from qualified hardware, full card transport qualification, provisioning and the separately developed Pokédex NFT Station. Hardware availability, qualification and independent audit claims MUST require separate evidence.

#### Scenario: A future agent plans hardware integration
- **WHEN** it reads the project baseline
- **THEN** it can identify the missing hardware work and cannot treat a passing software test as completed real-card qualification
