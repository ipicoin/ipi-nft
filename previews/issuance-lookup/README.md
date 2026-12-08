# Issuance lookup preview

The opt-in `lookup-preview` Cargo feature builds IPI NFT contract version `0.3.0-preview.1` for testing future collection ABI changes. It uses the v2 instantiation, execution and existing query paths. The preview reports its own version and retains the `ipi-nft-chip-v2` proof format. Each collection address has its own chip binding.

The published v2 release has its own Wasm checksum and deployment manifests. The Pokédex v2 profile accepts that pinned artifact. Exercise this preview in a disposable local collection.

## Lookup queries

```json
{"lookup_issuance":{"token_id":"item-1"}}
```

```json
{"lookup_token_by_chip":{"chip_public_key":"<base64 compressed P-256 public key>"}}
```

A well-formed locator can return `{"status":"absent"}` or a status of `active` or `burned` with the full `issuance` record. Both routes return the same record. A burned issuance remains queryable. Malformed inputs and storage errors are query failures and should leave the station's status unresolved.

## Verification

From the repository root, run `npm run test:preview` to check the preview and build `artifacts/lookup-preview/ipi_nft_lookup_preview.wasm`. Its release manifest appears in the same directory after the optimized Wasm passes the IPI decoded Wasm size limit of 819,200 bytes and the CosmWasm VM test. The tests run mint, transfer and burn with the public v2 fixture and exercise both indexes. Run `npm run schema:preview` to regenerate the lookup schemas. [Lookup schemas](schema/), [v2 schema](../../schema/ipi-nft.json)
