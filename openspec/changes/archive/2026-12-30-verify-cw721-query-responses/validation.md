## Validation

- The new malformed UTF-8 test failed before the decoder change.
- Node 24 type check passed. All 44 SDK and CLI tests passed in a temporary working copy.
- The release simulation passed against a local REST fixture and the existing Wasm file. It checked the transferred owner separately from the initial owner and a burned token without an owner query.
- Local links in the README, deployment notes and reader specification resolved. The strict change check and repository spec checks passed.
- No contract rebuild, real chip, issuer keyring, network transaction or live deployment was involved.
