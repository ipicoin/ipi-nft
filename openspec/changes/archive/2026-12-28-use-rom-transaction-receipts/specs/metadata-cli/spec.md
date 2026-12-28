# Spec Delta

## ADDED Requirements

### Requirement: Recover an exact unsigned handoff

The CLI SHALL record the proof request digest and bind at most one unsigned output digest to that request within a selected journal. Recovery SHALL still verify the input and proof. Evidence lives in `sdk/cli.ts`, `rom/mod.rs` and `tests/cli.test.ts`.

#### Scenario: An operator repeats a handoff after restart
- **WHEN** the same valid request and proof target a different unused output file
- **THEN** the CLI writes identical unsigned content
- **AND** a conflicting unsigned result for the same request fails before output

### Requirement: Detect conflicting transaction observations

After the existing node checks, the CLI SHALL accept one successful transaction height per chain and hash in a selected journal. Repeated verification SHALL query the node again.

#### Scenario: A trusted node reports another height
- **WHEN** the node now places the same transaction on the same chain at a different height
- **THEN** the CLI refuses confirmation and retains the original height
