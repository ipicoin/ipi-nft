## ADDED Requirements

### Requirement: Choose the network and NFT destination explicitly

The collection CLI SHALL require a chain ID. Before constructing a mint request, mint message or owner action, the CLI and SDK SHALL reject the NFT collection itself as the initial owner or recipient. A send callback SHALL require an IPI contract-format receiver.

#### Scenario: An operator omits the network
- **WHEN** collection-message has no chain ID
- **THEN** it fails without selecting a legacy network or writing a file

#### Scenario: The target would strand the item
- **WHEN** a caller supplies the NFT collection itself as owner, transfer recipient or callback receiver, or a 20-byte account as a callback receiver
- **THEN** the tool refuses the request before emitting a message

#### Scenario: A wallet transfers to another account
- **WHEN** the current owner and chip authorize a transfer to a different IPI account
- **THEN** the unsigned message preserves the signed recipient, sequence and expiry
