# Validation on 12 December 2026

The loopback CLI test reproduced a successful deployment check against a stale
minter before the fix. The new reader tests also reproduced acceptance of a
changed issuer or first owner, ambiguous URLs and uncancelled response streams.

With Node.js 24.22.2, `npm run check`, all 38 tests in `npm test`, the loopback
integration in `npm run test:release` and strict `npm run check:specs` passed.
The deployment test used the retained v2 Wasm and a simulated REST node. It
covered handover, token reads, malformed profiles and five-field files.

Offline Docker checks used the installed Rust check and pinned optimizer images
with a read-only source mount. Formatting and Clippy passed. Native tests
passed for v2 (17) and the lookup preview (18). Both retained Wasm artifacts
passed their VM scenarios. The native compiler reported an unused cdylib
target on musl and the VM printed a libunwind FDE warning in each run.

The checks used software fixtures and retained release bytes. No live chain,
physical card or fresh Wasm release was involved.
