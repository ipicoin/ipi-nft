## ADDED Requirements

### Requirement: Recheck the exported NTAG deployment

The CLI SHALL validate the complete NTAG profile, chain ID and minter address on reading a deployment with a profile or schema version. The `verify-deployment` command SHALL compare a recorded minter to the current minter. Five-field deployment files SHALL remain usable.

#### Scenario: An exported manifest is incomplete or inconsistent
- **WHEN** a versioned manifest lacks the recorded minter or contradicts the approved profile
- **THEN** the CLI refuses to use it

#### Scenario: A collection changes minter
- **WHEN** the current minter differs from the one in the manifest
- **THEN** deployment verification fails
- **AND** token lookup remains independent of the current minter
