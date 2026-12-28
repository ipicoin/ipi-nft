# IPI Digital (IPID)

Use this independent CW721 collection for ordinary digital ownership and fixed-price sales. The [R1 release record](../deployments/ipi-r1-finance-37905100-1.digital.json) pins the collection, the two confirmed transactions and the build inputs. [Physical objects](../README.md) keep their own address, chip authorization and owner history. An IPID token gives no control over a physical object or its chip.

## Finance deployment on 21 December 2026

| Field | Verified value |
| --- | --- |
| Chain | `ipi-r1-finance-37905100-1` |
| Collection | `ipi1nc5tatafv6eyq7llkr2gv50ff9e22mnf70qgjlv737ktmt4eswrq5df8fy` |
| Code ID | `2` |
| SHA-256 | `d315bbd60df038f07eba2d748a683ca7b947d6379f9384edc8870e9678e30031` |
| Upload | Height 2275652, gas 4241316 of 5100000, fee 0.0051 IPI |
| Instantiation | Height 2275662, gas 209517 of 500000, fee 0.0005 IPI |
| Initial minter | `ipi1p6v55f02nfyuhk4e3srmt9vua5pqmpd9j2rkzr` |
| Wasm administrator | None |

Both transaction results were successful. The instance started with zero tokens, no listings and no attached funds. Together the transactions cost 0.0056 IPI. The Wasm and the signed upload's decompressed payload matched byte for byte. The release was built from a working tree. Use the source digest and Wasm checksum to identify this build.

From the repository root, run `node digital/verify.mjs` with Node.js 24 and a trusted R1 REST tunnel on loopback port 11317. This uses GET requests only. It checks the chain, synchronization, two receipts, bytecode, immutable contract identity, fees and queries. It reports the current minter, which can legitimately change. It trusts the server for chain state. Archive nodes may be needed after pruning. Wallet verifies the code and owner directly without requiring historical receipts.

## Use the collection

Wallet's **My NFTs** view lists the IDs currently owned by the connected card's IPI account. Refresh it once a transaction has been confirmed. Use a native R1 signer to execute messages at the address above. Keep the chain ID and contract fixed. The Wallet inventory performs reads only. R1 code ID 2 has no relation to a vault on another chain.

The [ABI](schema/ipi-digital.json) is authoritative. Each line in this example is a separate JSON message. Replace sample addresses, metadata URI, height, price and listing ID with verified values. Use decimal strings for aipi, listing IDs and offer expiry heights. One IPI is 10^18 aipi.

```jsonl
{"mint":{"token_id":"item-1","owner":"<seller>","token_uri":"ipfs://<CID>","extension":null}}
{"list":{"token_id":"item-1","price":"10000000000000000","expires_height":"<future block height>"}}
{"buy":{"token_id":"item-1","listing_id":"<current listing ID>"}}
{"transfer_nft":{"token_id":"item-1","recipient":"<recipient>"}}
```

1. The minter issues a unique ID, 1 to 128 ASCII letters, digits or `._:-`. Use a pinned IPFS CID for public metadata. The URI is immutable, while the data behind an HTTPS address can change. Burning permanently reserves the ID.
2. The current owner can list, replace or cancel an offer with `{"cancel":{"token_id":"item-1"}}`. Each listing receives a new ID. Query `{"listing":{"token_id":"item-1"}}` before signing. Check the seller, token, listing ID, exact price and expiry. The offer is invalid at its expiry height.
3. The buyer attaches exactly the listing price in a single `aipi` coin to **buy**. The example price is 0.01 IPI. A native CLI would use `--amount 10000000000000000aipi` for that example. The network fee is separate. The contract sends the full amount to the seller in the same transaction. A failed payment reverts title, approvals and listing changes. A failed transaction can still incur a network fee. Never send a separate bank payment to the contract.
4. The new owner can transfer to another account. Check the recipient independently. For a contract implementing the CW721 receiver callback, use `send_nft` with its agreed base64 message. A direct transfer to an incompatible contract can strand the token. Confirm height and result code, then check `owner_of` and both wallets' `tokens`.

## Permissions and limits

- Only **buy** accepts funds. There is no fee collector, refund path for direct deposits, privileged seizure, metadata overwrite, recovery or migration entry point.
- The minter may issue additional distinct items without a supply ceiling. `update_minter_ownership` supports proposal, acceptance and permanent renunciation. The issuer has no automatic rights to an existing NFT.
- Owners can grant expiring permissions via `approve` and `approve_all`. Revoke with `revoke` and `revoke_all`. Approvals can move an item without payment. A collection operator also covers future items of that owner. Review grants before buying. The contract allows 32 approvals per token including expired entries. Revoke old entries to free slots.
- Only the owner can list, cancel or burn. A transfer, send, purchase or burn removes the offer and token-specific approvals. A rejected receiver callback rolls back the transaction.
- Query `owner_of`, `nft_info`, `tokens`, `all_tokens`, `num_tokens`, `approval`, `approvals`, `operator`, `all_operators` or `listings`. Page sizes default to 10 and cap at 30. For listings follow `next_start_after` until null, even after an empty page of expired offers.
- The collection checks the original chain ID on every execution. A chain-ID change needs a continuity plan before a network upgrade. REST is a trusted view of state. Public endpoints may observe queried accounts.

## Reproduce the build

To exercise an existing `digital/artifacts/ipi_digital.wasm` without rebuilding,
run `bash scripts/test-wasm.sh digital` from the repository root with Docker.
This explicitly selects the [VM test](../tools/wasm-tests/tests/digital.rs)
that the default physical collection suite skips. It checks the payout message
and ownership indexes. Confirming an actual bank settlement requires separate
chain evidence.

The sibling integration repository's `npm run verify:rom` checks Wallet's Vault
purchase plan against a simulated listing, including exact aipi values above
`2^53`, a replaced offer and the expiry block. These decisions run in Wallet
before signing. The Digital contract independently checks the submitted
listing ID and attached funds.

Run `bash digital/check.sh` from the repository root with Docker for linux/amd64. It formats in check mode, lints, tests, generates the ABI, builds locked Rust sources, optimizes with the pinned image and executes the optimized output in cosmwasm-vm. Compare `digital/artifacts/checksums.txt` and `bash digital/source-hash.sh` to the release record. The latter hashes a sorted list of contract source, Cargo files, Dockerfile and build script checksums. The standalone workspace keeps the physical v2 release inputs independent.

CW721 0.20 depends on the legacy 0.16 package for the two-field ContractInfoResponse of its migration helper. The local [compatibility type](legacy-info/src/lib.rs) supplies only those fields. This avoids duplicate CosmWasm 1.x and 2.x Wasm exports. IPI Digital has no migration hook.

For a separate deployment, first check the chain and existing instances, verify the release bytes, simulate both transactions, cap the fees and confirm each receipt before continuing. Use `tx wasm store` with the optimized file, then `tx wasm instantiate` with its confirmed code ID, `--no-admin`, no funds and the four fields in the [instantiate schema](schema/raw/instantiate.json). Verify the new address through its own pinned manifest. Do not reuse the R1 record on another network.

See the [authorization and rollback tests](tests/market.rs), [optimized VM test](../tools/wasm-tests/tests/digital.rs) and [runtime support notes](../SECURITY.md). These are engineering checks. An independent audit remains open.
