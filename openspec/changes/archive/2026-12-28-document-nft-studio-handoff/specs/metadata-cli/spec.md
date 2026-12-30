# Spec Delta

## MODIFIED Requirements

### Requirement: Export a verified deployment for the Pokédex NTAG profile

The `pokedex-deployment` CLI command SHALL export a versioned NTAG manifest for NFT Studio containing the chain ID, trusted REST URL, collection address, decimal code ID, approved Wasm SHA-256, profile, protocol, contract version and verified minter. Before writing it, the CLI SHALL verify the NTAG-compatible chain ID, deployment, no-admin policy, Tokenomy v2 artifact and expected minter through the configured node.

#### Scenario: The intended NTAG collection is live

- **WHEN** the selected immutable collection reports the expected issuer, contract version and proof protocol and its downloaded Wasm matches the approved NTAG pin
- **THEN** the CLI writes a versioned manifest retaining the original five deployment fields that NFT Studio can load

#### Scenario: The collection or node does not match

- **WHEN** the chain ID, artifact, deployment or minter differs or verification fails
- **THEN** the CLI fails before creating the output file
