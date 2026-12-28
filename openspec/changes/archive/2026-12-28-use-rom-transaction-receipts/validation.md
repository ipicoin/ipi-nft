# Local verification

On 28 December 2026 the Node 24 CLI passed an offline clean dependency install,
`npm run check` and all 42 tests via `npm test`. The built IPI ROM host used SQLite
with test directories and memory databases. The CLI tests exercised exact replay
after restart, a changed proof, conflicting heights and the existing shared vectors.
Strict `npm run check:specs` passed for active, current and archived records.
No live node, signing account, hardware, Wasm rebuild or deployment was involved.
