## MODIFIED Requirements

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
