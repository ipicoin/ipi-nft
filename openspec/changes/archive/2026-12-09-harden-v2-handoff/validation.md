# Validation

- Node.js 24.22.2 passed the TypeScript check, 35 SDK and CLI tests and the release handoff integration test. The action CLI accepted the 65,536-byte callback and rejected oversized payloads and files.
- The pinned Docker toolchain passed formatting, Clippy and 17 native v2 tests, including the custody round trip. Regenerating the v2 ABI produced no changes.
- The default optimized Wasm passed the CosmWasm 2.3.4 VM lifecycle and reproduced the deployed 815,636-byte artifact byte for byte. Its SHA-256 is `31c5713031532e33e5718107d03c2e44264058c98c9f2fd455464dcbe97d1d77`.
- The opt-in preview passed formatting, Clippy, 18 native tests and the optimized VM lifecycle. Its 817,512-byte Wasm is below the 819,200-byte IPI decoded code limit. The preview SHA-256 is `988fda756b4f6574cb1cd46480c467f84f849936d7c3426ca2ecfc31bf4072a8`. Both lookup schemas were generated from the preview feature.
- The Tokenomy harness ran 86 signed transaction scenarios against the final preview in the local native IPI application using Cosmos SDK secp256k1 and secp256r1 accounts. It observed matching absent, active and burned results through both lookup routes.
- The actual Pokédex NTAG client accepted the CLI-generated profile manifest using the rebuilt v2 Wasm over simulated REST. It accepted the five-field legacy file and rejected profile or expected-minter mismatches in their relevant checks.
- The preview and handoff checks use disposable local state or a simulated node. Physical NFC hardware and deployed-network behavior require separate qualification.
