# reader-authentication Specification

## Purpose
Define how a reader authenticates a fresh chip response against an operator-approved IPI deployment and current issuance state.

The [client](../../../sdk/client.ts) gathers REST evidence and verifies the
[challenge](../../../sdk/core.ts). The [adapter](../../../sdk/reader.ts) submits
deployment and identity comparisons to [ROM](../../../rom/reader.rs).
[Client tests](../../../tests/client.test.ts) cover changed and burned items.
[Core tests](../../../tests/core.test.ts) cover one-attempt challenges and expiry.
See [reader trust boundaries](../../../SECURITY.md#reader-and-content-protections).

## Requirements

### Requirement: Readers verify an approved deployment before trusting issuance
The reader SHALL validate its configured chain ID, collection address, code ID, Wasm checksum, downloaded code, protocol identity/version and absence of an upgrade administrator. It MUST reject mismatches before authenticating an item.

#### Scenario: Deployment has an administrator or changed code
- **WHEN** the queried deployment has an administrator or its downloaded bytecode does not match the approved checksum
- **THEN** authentication fails

### Requirement: Issuance is checked against its permanent binding
The reader SHALL validate the issuance identity, chip public key and recomputed binding hash. It SHALL distinguish current NFT ownership from physical authenticity and reject burned issuance during authentication.

#### Scenario: On-chain metadata commitment is inconsistent
- **WHEN** issuance fields do not reproduce the recorded binding hash
- **THEN** the reader rejects the issuance

### Requirement: Challenges are random expiring and single-attempt
The reader SHALL generate an independent cryptographically random 32-byte nonce for each authentication attempt. Challenges SHALL default to a 30-second lifetime, allow configured integer lifetimes from 1 to 60000 milliseconds, and be consumed by the first verification attempt, including failure. Exposed bytes MUST NOT permit mutation of the stored challenge.

#### Scenario: Proof or challenge is replayed
- **WHEN** a signature from another nonce is supplied or verification is attempted twice
- **THEN** the challenge cannot authenticate the chip

#### Scenario: Caller mutates returned challenge bytes
- **WHEN** a caller modifies an exposed nonce, message or original binding input
- **THEN** the stored challenge retains its original nonce and binding

### Requirement: Exchanges are bounded and state is rechecked
Authentication SHALL time out a stalled exchange, notify the adapter through an abort signal and reject invalid or expired proofs. After a valid response, it SHALL reload the deployment and issuance, reject burned or changed identity, and return the current observed owner.

#### Scenario: Card exchange stalls
- **WHEN** the adapter has not returned a signature before the configured deadline
- **THEN** authentication rejects and its abort signal requests cancellation of physical I/O

#### Scenario: NFT burns during the exchange
- **WHEN** a chip signs correctly but the NFT is burned before the post-proof state check
- **THEN** authentication fails

#### Scenario: Issuance history changes during the exchange
- **WHEN** the recorded issuer or initial owner changes between the two reads
- **THEN** the reader MUST reject the result even if the current owner, binding and key appear valid

### Requirement: Trusted-node access is constrained and explicit
REST access SHALL use HTTPS except on loopback, reject embedded credentials, query strings and fragments, refuse redirects, and apply request timeouts and streamed response limits. Ordinary JSON responses SHALL be bounded to 1 MiB and code-download responses to 4 MiB. The client MUST be documented as relying on a trusted node rather than independently verifying consensus.

#### Scenario: Server streams an oversized response
- **WHEN** response bytes exceed the applicable limit regardless of the advertised content length
- **THEN** the request fails and its response stream is cancelled

#### Scenario: Chip supplies its own collection configuration
- **WHEN** a chip advertises an address outside the operator-approved deployment
- **THEN** that advertisement does not establish a trusted collection for authentication

#### Scenario: A REST response is rejected before reading
- **WHEN** HTTP status or advertised length causes the request to fail
- **THEN** the client MUST cancel any unread response body

### Requirement: Local ROM reader policy
The reader in `sdk/client.ts` SHALL apply local ROM actions to pinned deployment evidence and token identity before accepting authentication, including a fresh observation after the proof. See `rom/` and `tests/client.test.ts`.

#### Scenario: Changed identity
- **WHEN** a reader gets a valid proof but observes a different binding, issuer, initial owner or chip key on the next query
- **THEN** authentication fails even when the proof alone would pass.

### Requirement: Decode smart query responses losslessly

The SDK in `sdk/client.ts` SHALL accept a JSON object or a standard base64 representation of a UTF-8 JSON object in smart query responses. It SHALL reject damaged base64 and invalid UTF-8 before using response fields. Reader tests in `tests/client.test.ts` exercise both forms.

#### Scenario: An encoded response is damaged

- **WHEN** a node supplies invalid UTF-8 in encoded JSON or extra non-base64 characters
- **THEN** the query fails without returning a replacement value

#### Scenario: Ownership changes after mint

- **WHEN** the current CW721 owner differs from the original owner
- **THEN** token lookup reports the current owner and preserves the initial owner
- **AND** after burn the lookup returns a null owner without requesting an active CW721 token
