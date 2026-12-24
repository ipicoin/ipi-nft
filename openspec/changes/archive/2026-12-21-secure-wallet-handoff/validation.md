# Validation on 21 December 2026

- Node.js 24 with clean locked npm dependencies passed type checks, 41 tests and the deployment handoff test. The developer-only skills dependency is pinned to 1.12.1 to update its archive dependency. npm audit reported no findings.
- Rust formatting, Clippy, 17 contract tests and two protocol tests passed. The pre-existing optimized chip v2 artifact passed its VM test. No v2 runtime bytecode changed. The new SDK checks protect cooperating clients. The immutable deployed chip contract cannot enforce an additional off-chain guard against a custom sender.
- The station's desktop build, validation, 126 Vitest tests and 30 Python tests passed. The old Java Card profile is offline for historical probes and exports. The ecosystem suite passed 34 checks. An isolated native R1 exercise passed 43 physical wallet cases with synthetic keys and chip proofs.
- The finance v2 identity was checked against a trusted node. This does not qualify hardware, exercise a physical transfer on the live chain, or guarantee that a receiving contract can return tokens.
