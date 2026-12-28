# Working on IPI NFT

IPI NFT connects physical objects to immutable chip identities in a CosmWasm CW721 collection on IPI. This repository contains the contract, TypeScript SDK, unsigned-message CLI, tests and a [native NTAG evaluation module](native/ntag/README.md). Qualified hardware, provisioning and NFT Pokédex remain separate. Verify native imports with `python3 -I -S native/ntag/build.py --check`. Run the Go tests from `native/ntag`.

## Start here

1. Read [the OpenSpec guide](openspec/README.md) and the specs relevant to the requested change.
2. Inspect `git status --short`, then `npx --no-install openspec list --json` for active work. Preserve unrelated user changes.
3. Read the implementation and tests named by the capability's evidence map before editing.
4. Use [SECURITY.md](SECURITY.md) and [the chip protocol](docs/CHIP-PROTOCOL.md) for trust boundaries and wire compatibility.

The user's requested scope controls whether work is planning-only or includes implementation. Record assumptions and keep authorized work moving; do not invent additional approval steps merely because a local plan was written. Surface unresolved decisions that actually change the requested behavior.

## Project map

| Area | Source and evidence | OpenSpec capability |
| --- | --- | --- |
| Issuance, transfers, burning, queries | `contracts/ipi-nft/`, `schema/`, contract integration tests | [nft-contract](openspec/specs/nft-contract/spec.md) |
| Digital ownership and sales | `digital/`, `tools/wasm-tests/tests/digital.rs` | [digital-collection](openspec/specs/digital-collection/spec.md) |
| Encoding and cryptography | `sdk/core.ts`, `contracts/ipi-nft/src/proof.rs`, `protocol/vectors.json` | [chip-proof-protocol](openspec/specs/chip-proof-protocol/spec.md) |
| Trusted-node reader | `sdk/client.ts`, `sdk/reader.ts`, `rom/reader.rs`, `tests/client.test.ts` | [reader-authentication](openspec/specs/reader-authentication/spec.md) |
| Metadata and unsigned messages | `sdk/cli.ts`, `sdk/core.ts`, `sdk/journal.ts`, `rom/cli.rs`, `rom/mod.rs`, `tests/cli.test.ts` | [metadata-cli](openspec/specs/metadata-cli/spec.md) |
| ABI, builds, release provenance | `scripts/`, `tools/wasm-tests/`, `deployments/`, CI | [build-release](openspec/specs/build-release/spec.md) |
| Typed lookup preview | `previews/issuance-lookup/`, preview VM test | [issuance-lookup](openspec/specs/issuance-lookup/spec.md) |
| Future hardware and limits | `docs/CHIP-PROTOCOL.md`, `SECURITY.md` | [hardware-boundary](openspec/specs/hardware-boundary/spec.md) |
| Agent collaboration | `openspec/`, `.agents/skills/`, this file | [ai-workflow](openspec/specs/ai-workflow/spec.md) |

## Change workflow

- Main specs in `openspec/specs/` describe the agreed system; active changes in `openspec/changes/` describe proposed deltas. The archive is a record of completed work.
- For behavioral changes, record proposal, affected capability deltas, applicable design and checkbox tasks before implementation. Use the CLI's schema instructions rather than inventing templates.
- For documentation, presentation or refactoring with no requirement change, an OpenSpec change can set `skip_specs: true` in its generated `.openspec.yaml`.
- Use the checked-in `.agents/skills/openspec-*/SKILL.md` workflows when applicable. Read the relevant skill before using it. Keep generated skills unedited; put project-specific instructions in `openspec/config.yaml` or this guide.
- Mark tasks complete after the work and its relevant checks succeed. Record validation limits. Synchronize deltas and archive completed work through the CLI.
- When source and specs disagree, investigate and report the difference; do not silently weaken a requirement or claim unfinished behavior is implemented.
- Keep specifications and contributor documentation in English. Respond to the user in their chosen language.

## Critical invariants

- Use `ipi-nft-chip-v2` with secp256r1 (NIST P-256) object chips, SHA-256 once, compressed keys and low-S compact signatures. Preserve historical v1 records separately. Wallet account k1/r1 signatures are independent of chip proofs.
- Mint proofs bind issuance; reader proofs authenticate possession. Transfer/send/burn require the current NFT owner as sender plus a distinct chip action proof with sequence and expiry. Read [action rules](docs/OWNER-CHIP-ACTIONS.md) when changing any ownership route. NFT ownership never grants native bank-payment authority.
- Keys, metadata commitments and token IDs cannot be replaced or reused within a collection, even after burning. NFT ownership is authoritative; approvals cannot bypass the owner or chip. Recovery and key replacement are absent.
- The supported collection has no upgrade administrator. Readers must pin and verify deployment identity; REST state still depends on a trusted node.
- Readers generate fresh one-attempt nonces, enforce expiry and recheck state after the card exchange. Physical adapters must honor cancellation.
- Production chip keys are generated inside qualified hardware and remain non-exportable. The public fixture key is test-only. The CLI never accepts chip private keys or account seeds, and never signs or broadcasts.
- Maintain the distinction between key possession, qualified hardware provenance, physical proximity and legal/on-chain ownership. Describe “Infinite security” as an ambition with the documented limits.

## Verification

Follow [Quick start](README.md#quick-start) to provide the local ROM client and executable. Use Node.js 24 and `npm ci --ignore-scripts`. OpenSpec 2.3.0 is locked as a development dependency. Docker supplies the pinned contract toolchain and requires `linux/amd64` support. See `toolchain.lock.json` for exact contract pins.

| Change | Relevant checks |
| --- | --- |
| Specs, instructions, contributor docs | `npm run check:specs`; check local links and inspect affected documentation |
| SDK/CLI | `npm run check` and `npm test` |
| ROM rules or embedded NTAG profile | Rebuild the host and run `npm run verify:rom` in the sibling integration repository, plus the SDK/CLI checks here |
| Contract | `npm run test:contract` |
| IPI Digital | `bash digital/check.sh` |
| Contract ABI | `npm run schema`; inspect and commit generated `schema/` changes |
| Proof protocol | SDK tests, contract tests, shared vectors and `npm run build:contract` |
| Build/release | `npm run build:contract`, which executes the optimized Wasm and writes provenance only after success |
| Pokédex handoff | `npm run test:release` after the released v2 build |
| Typed lookup preview | `npm run test:preview` and `npm run schema:preview` |
| README artwork | Render the actual asset referenced in README and inspect the result at desktop and narrow widths |

Run checks appropriate to the changed paths and report actual results. A green software test is not real-card qualification, a new chain deployment or an independent audit. Generated `dist/`, `target/`, `artifacts/`, `node_modules/`, local data and secrets stay untracked.

Deployment procedures are in [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md). Recorded testnet identity is in `deployments/`; historical reviews and readiness notes are dated observations, not a live network status check.
