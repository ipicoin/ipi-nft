# Design

## Context

The public SDK deployment type has five fields. CLI exports carry additional NTAG profile fields and a snapshot of the minter.

## Goals / Non-Goals

Preserve the SDK API, CLI output, contract ABI and chip protocol. Keep existing token reads available after an authorized minter rotation.

## Decisions

- Inspect the original file in `sdk/cli.ts` before reducing it to the SDK deployment type. Either profile marker selects strict NTAG validation. Require all approved profile fields, the NTAG chain format and a valid minter. This avoids changing the shape of the common SDK type.
- Share the current minter comparison between export and deployment verification. Only check for a live match when verifying a deployment with a recorded minter. Requiring a live match for token reads would make previously issued items unreadable following a handover.
- In `sdk/client.ts`, compare issuer and initial owner after a proof. Comparing all token fields would reject ordinary changes of owner.
- Cancel HTTP failure and oversized response streams before returning errors. Reject REST URLs whose serialization could hide path suffixes or exceed the import limit.

## Risks / Trade-offs

- A five-field file carries no evidence of the intended minter. Operators must retain and authenticate the full export.
- `tests/client.test.ts` simulates reader and stream changes. `tests/integration/pokedex-deployment.test.ts` exercises the CLI with retained Wasm over loopback. Neither test confirms live network state or physical card behavior.
