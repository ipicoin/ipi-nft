# Validation on 15 December 2026

- The NFT import matches all 19 original Tokenomy files at `f5272f87`.
  Source validation rejected altered files, a substituted manifest, a missing
  signer and a symbolic link.
- The native Go tests, race detector and vet passed. The verifier accepted
  the shared vectors and the six archived Tokenomy run-08 cases. Failed
  signing, invalid responses and cancellation released no usable proof.
- The imported C recipes built the pinned nxmw SDK and worker. The SDK
  link check and synthetic transport test passed. The actual worker with
  a deliberately absent reader returned an error and left no snapshot.
- NFT passed TypeScript checks and 38 tests. NFT Pokédex passed 118 Vitest
  and 30 Python tests. The ecosystem passed 34 compatibility checks.
- Debian and AppImage verification passed. The packaged proof tool matched
  the independently built NFT executable byte for byte. It accepted the
  mint and transfer vectors and rejected single-byte changes in isolation.

No physical chip, genuine credential set or live chain was used. The C
evaluation worker requires a separately approved device configuration.
The contract, ABI, unsigned transaction CLI and on-chain deployment are unchanged.
