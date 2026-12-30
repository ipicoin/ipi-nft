# hardware-boundary Specification

## Purpose
Keep future secure-element integration requirements explicit while accurately describing the software and hardware evidence currently available.

The [security model](../../../SECURITY.md), [chip protocol](../../../docs/CHIP-PROTOCOL.md)
and [provisioning guidance](../../../docs/DEPLOYMENT.md) define the qualification boundary.
The [NTAG build](../../../native/ntag/README.md) checks local imports against
[pinned hashes](../../../native/ntag/tokenomy.lock.json). The [worker tests](../../../native/ntag/device/nxpclient/nft_test.go)
use a simulated transport. Hardware qualification requires separate physical evidence.

## Requirements

### Requirement: Shipped software and pending hardware are distinguished
Project documentation SHALL identify the contract, SDK, CLI and native NTAG evaluation code as available. It MUST distinguish these from qualified hardware, full card transport qualification, provisioning and the separate NFT Pokédex preparation and NFT Studio writing applications. Hardware availability, qualification and independent audit claims MUST require separate evidence.

#### Scenario: A future agent plans hardware integration
- **WHEN** it reads the project baseline
- **THEN** it can identify the missing hardware work and cannot treat a passing software test as completed real-card qualification

### Requirement: A production chip profile protects its own identity
A qualified NFT profile MUST generate its secp256r1 (NIST P-256) private key internally, permanently lock the NFT binding and build fixed-purpose reader, mint and action messages from stored state. Its interface MUST prohibit private-key export/import, reset, rebinding and unrestricted signing with the NFT key.

#### Scenario: A generic wallet applet can reset or export its key
- **WHEN** it is considered for use as the NFT applet
- **THEN** it does not satisfy the required NFT profile without a separately qualified implementation

### Requirement: Provisioning and transport require real-device qualification
Hardware acceptance SHALL verify the exact silicon/OS/applet, key generation, curve/signature interoperability, persistent atomic binding, interrupted provisioning, management-key custody and reader cancellation. Production instructions MUST keep GlobalPlatform management credentials separate from NFT keys and omit secrets from logs.

#### Scenario: Power is interrupted while locking the binding
- **WHEN** the future hardware integration undergoes acceptance testing
- **THEN** qualification verifies that recovery cannot reset identity, expose a key or create a partially accepted issuance

### Requirement: Authenticity claims state their security boundary
Documentation SHALL explain that a valid signature proves key possession, while approved hardware provenance depends on trusted provisioning. It MUST describe relay and chip-transplant limits and distinguish physical authenticity from CW721 ownership. Marketing phrases such as “Infinite security” MUST NOT assert absolute immunity to hacking, cloning or counterfeiting.

#### Scenario: A genuine chip is relayed or moved to a counterfeit enclosure
- **WHEN** it answers a valid cryptographic challenge
- **THEN** the signature alone is not claimed to prove proximity or integrity of the original enclosure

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
