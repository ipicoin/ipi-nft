# Spec Delta

## ADDED Requirements

### Requirement: ROM command planning
The CLI in `sdk/cli.ts` SHALL obtain an unsigned command plan from local ROM even without a journal and require a successful matching transaction before recording a height. See `rom/` and `tests/cli.test.ts`.

#### Scenario: Invalid invocation
- **WHEN** the caller supplies an unknown operation or an unsupported option
- **THEN** processing stops before any file output or node request.
