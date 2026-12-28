# Issuance lookup preview

The opt-in `lookup-preview` Cargo feature builds IPI NFT contract version `0.3.0-preview.1` for testing future collection ABI changes. It uses the v2 instantiation, execution and existing query paths. The preview reports its own version and retains the `ipi-nft-chip-v2` proof format. Each collection address has its own chip binding.

The published v2 release has its own Wasm checksum and deployment manifests. The Pokédex v2 profile accepts that pinned artifact. Exercise this preview in a disposable local collection.

The [released reader](../../sdk/client.ts) requests `issuance` and checks
the contract version through [ROM](../../rom/reader.rs). The preview
retains the proof format but reports a different version. Keep its
bytecode and test records separate from the [NTAG profile](../../protocol/ntag-x-dna-v2.json).

## Lookup queries

```json
{"lookup_issuance":{"token_id":"item-1"}}
```

```json
{"lookup_token_by_chip":{"chip_public_key":"<base64 compressed P-256 public key>"}}
```

A well-formed locator can return `{"status":"absent"}` or a status of `active` or `burned` with the full `issuance` record. Both routes return the same record. A burned issuance remains queryable. Malformed inputs and storage errors are query failures and should leave the station's status unresolved.

## Verification

Start with the [repository setup](../../README.md#quick-start) and Docker
with `linux/amd64` support. From the repository root, run the preview checks
and inspect any generated changes.

```sh
npm run test:preview
npm run schema:preview
git status --short -- previews/issuance-lookup/schema
```

Look in `artifacts/lookup-preview/` for `ipi_nft_lookup_preview.wasm` and
`release.json`. The build enforces the 819,200-byte decoded Wasm limit.
The optimized VM tests exercise both indexes through mint, transfer and burn
with the public v2 fixture. The manifest is written after they pass.

Compare the [lookup schemas](schema/) with the [released v2 ABI](../../schema/ipi-nft.json)
when deciding which query names a reader can use.

With an existing preview artifact, `bash scripts/test-wasm.sh preview`
reruns the [VM lookup test](../../tools/wasm-tests/tests/wasm.rs).
The [native tests](../../contracts/ipi-nft/tests/lookup.rs) exercise
the feature directly. Neither check publishes a collection.
