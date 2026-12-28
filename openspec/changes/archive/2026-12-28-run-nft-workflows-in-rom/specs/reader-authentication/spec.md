# Spec Delta

## ADDED Requirements

### Requirement: Local ROM reader policy
The reader in `sdk/client.ts` SHALL apply local ROM actions to pinned deployment evidence and token identity before accepting authentication, including a fresh observation after the proof. See `rom/` and `tests/client.test.ts`.

#### Scenario: Changed identity
- **WHEN** a reader gets a valid proof but observes a different binding, issuer, initial owner or chip key on the next query
- **THEN** authentication fails even when the proof alone would pass.
