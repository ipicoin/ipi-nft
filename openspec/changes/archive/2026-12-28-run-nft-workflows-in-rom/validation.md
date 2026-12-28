# Offline verification

2026-12-28. Built the shared ROM host in locked, offline release mode. Ran
`npm run check`, `npm test` (43 passed), `npm run test:release` (one approved
Wasm handoff test passed), and `npm run check:specs`. Checks include a missing
host, rejected deployment pins, conflicting transaction observations, owner
changes, stale chip proofs, and malformed handoffs. Existing local Wasm was
used. No contract rebuild, chain deployment, external submission, physical
card test or hardware certification.
