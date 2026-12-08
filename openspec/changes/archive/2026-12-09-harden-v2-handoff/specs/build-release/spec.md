# Build release delta

## ADDED Requirements

### Requirement: Rebuilding the approved v2 artifact preserves its checksum

Release verification SHALL compare the actual optimized Wasm bytes to the approved compatibility profile.

#### Scenario: Reproduction of the deployed v2 artifact

- **WHEN** the optimized v2 build is verified for handoff to Pokédex
- **THEN** its SHA-256 equals the approved v2 checksum
