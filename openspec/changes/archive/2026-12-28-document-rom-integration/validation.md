# Documentation verification

28 December 2026. A temporary copy of the current sources used Node.js 24,
the local ROM kit and the existing approved v2 Wasm. The kit's client and
host matched the integration workspace byte for byte.

- Offline `npm ci --ignore-scripts`, `npm run check` and all 43 SDK and CLI tests passed.
- The CLI help and README metadata example ran in that copy. The image
  and metadata hashes matched the generated files and publication stayed disabled.
- `npm run test:release` passed against a simulated REST node.
- `python3 -I -S -B native/ntag/build.py --check` checked local imported sources.
- All seven README paths were covered. Local link and heading checks passed.
  The nine requirement sections matched their pre-edit contents byte for byte.
- Strict change validation, `npm run check:specs` and `git diff --check` passed.

These checks used no upstream checkout, external transaction, hardware or
hosted CI job. The contract, artwork and ROM executable were unchanged.
