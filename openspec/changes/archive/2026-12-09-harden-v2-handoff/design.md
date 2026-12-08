# Design

## Context

Existing collections pin the exact v2 Wasm and cannot gain new query routes. A production station can already verify the five-field deployment file, and the CLI verifies the configured minter before producing it.

## Goals

- Preserve v2 proof vectors, ABI and release checksum.
- Make the CLI export describe the verified deployment and NTAG compatibility profile.
- Exercise typed lookup against the existing issuance and chip-index state in a separately built preview.

## Decisions

- Keep the compatibility descriptor next to the v2 protocol fixtures. The SDK exports the descriptor, and the release handoff test compares its checksum with the newly built artifact and the recorded deployment.
- Keep the original manifest fields as the top-level deployment input, with additive version, profile and minter fields.
- Derive the action file limit from the maximum encoded callback plus room for the bounded action context. Keep the smaller limit for ordinary JSON inputs.
- Build lookup as an explicit Cargo feature on the same query state and execution paths. The preview has a distinct version and artifact path. An independent wrapper exceeded the IPI code upload limit. The feature reuses the existing message and issuer record encodings and the default artifact check guards against production drift.
- Exercise custody using a receiver that accepts the NFT and then releases it as the current owner using a new chip proof. The test documents the recipient integration requirement.

## Risks and validation

Run the JS, Rust, optimized Wasm and ABI checks. Compare the actual v2 Wasm to the approved artifact and exercise the versioned manifest against a simulated REST server using the real artifact. Run the actual preview Wasm through the VM and enforce the IPI decoded Wasm limit. Hardware and deployed-network qualification require separate evidence.
