# Metadata and CLI delta

## ADDED Requirements

### Requirement: Action files carry the complete supported callback payload

The action CLI SHALL accept callback bytes up to the SDK limit of 65,536 bytes and SHALL reject oversized payloads and oversized input files.

#### Scenario: Maximum callback payload

- **WHEN** an otherwise valid send request supplies a 65,536-byte callback as hex
- **THEN** the CLI can prepare the unsigned action message

## MODIFIED Requirements

### Requirement: Export a verified deployment for the Pokédex NTAG profile

The CLI SHALL export a versioned Pokédex manifest containing the chain ID, trusted REST URL, collection address, decimal code ID, approved Wasm SHA-256, profile, protocol, contract version and verified minter. Before writing it, the CLI SHALL verify the NTAG-compatible chain ID, deployment, no-admin policy, Tokenomy v2 artifact and expected minter through the configured node.

#### Scenario: The intended NTAG collection is live

- **WHEN** the selected immutable collection reports the expected issuer, contract version and proof protocol and its downloaded Wasm matches the Pokédex pin
- **THEN** the CLI writes a versioned manifest retaining the original five deployment fields that the Pokédex NTAG profile can load

#### Scenario: The collection or node does not match

- **WHEN** the chain ID, artifact, deployment or minter differs or verification fails
- **THEN** the CLI fails before creating the output file
