<p align="center">
  <img src="docs/assets/ipi-nft-banner.png" alt="IPI NFT — Open-source contract. Physical objects. Cryptographic identity." width="100%" />
</p>

<p align="center">
  <strong>Your object. Its cryptographic identity. On IPI.</strong><br />
  Open-source CW721 contract · P-256 chip proof protocol · TypeScript SDK · Command-line tools
</p>

<p align="center">
  <a href="#built-for-ipi-secure-elements">IPI secure elements</a> ·
  <a href="docs/DEPLOYMENT.md">Deploy on IPI</a> ·
  <a href="docs/CHIP-PROTOCOL.md">Chip protocol</a> ·
  <a href="openspec/README.md">OpenSpec</a> ·
  <a href="docs/REVIEW.md">Repository review</a> ·
  <a href="SECURITY.md">Security model</a>
</p>

---

# IPI NFT

IPI NFT binds an object’s chip public key to a CW721 token on IPI. A reader can
ask the chip to sign a fresh challenge and look up the current on-chain owner.
The owner and chip must both authorize a transfer, a send to a contract or a burn.

This repository ships the [CosmWasm contract](contracts/ipi-nft/), [TypeScript SDK](sdk/)
and a [CLI](sdk/cli.ts) that prepares unsigned messages. The optional
[NTAG X DNA module](native/ntag/README.md) includes the original Tokenomy
signer for authenticated reader evaluation and the verifier used by both NFT
applications. `ipi-nft-pokedex` prepares the chip without content.
`ipi-nft-studio` writes and verifies the NFT and exports an unsigned mint.
The collection issuer signs and submits the transaction.
Hardware qualification and an independent security audit remain open.

| Choose a starting point | What you need |
| --- | --- |
| [Trade IPI Digital](digital/README.md) | A funded R1 account and a CosmWasm signer. Digital tokens have a separate contract and no chip proof. |
| [Prepare an item](#prepare-an-item) | An image and the [local CLI with ROM](#quick-start). Metadata preparation works offline. |
| [Integrate a reader](#integrate-a-reader) | A trusted deployment record, a REST node and a chip adapter. |
| [Issue a collection](docs/DEPLOYMENT.md) | A verified release, a native IPI account and an approved provisioning process. |
| [Transfer, send or burn](docs/OWNER-CHIP-ACTIONS.md) | The current owner’s account and a fresh action proof from the bound chip. |

## Quick start

Use **Node.js 24** on Linux. The SDK and CLI load `@ipi/rom` from
`../ipi-ecosystem-integration/rom/node`. Provide this client and its matching
`rom/target/release/ipi-rom` executable before installing dependencies.

For a source build, follow the sibling `ipi-ecosystem-integration/rom/README.md`
to arrange ROM, ROM-extras and all eight product checkouts. With Rust 1.99
and a C compiler, run `(cd ../ipi-ecosystem-integration && npm run build:rom)`
from this repository. Rebuild after changing [NFT rules](rom/) or the
[embedded NTAG profile](protocol/ntag-x-dna-v2.json).

On an isolated runner, a verified build kit can supply the client and executable.
The [CI workflow](.github/workflows/ci.yml) accepts a prepared sibling or
`IPI_ROM_KIT_URL` and `IPI_ROM_KIT_SHA256` for the approved HTTPS archive.
Use a credential-free URL and inputs cleared for pull request jobs.

Then run the following in `ipi-nft`. The tests build the SDK and CLI first.
For the CLI alone, replace `npm run check` and `npm test` with `npm run build`.

```sh
npm ci --ignore-scripts
npm run check
npm test
npm run nft -- help
```

The [CLI tests](tests/cli.test.ts) exercise host loss, invalid proofs and
conflicting retries. For cross-product checks, install the five TypeScript
projects as described in the integration repository and run
`(cd ../ipi-ecosystem-integration && npm run verify:rom)`. Its NFT tests cover
the handoff from NFT Pokédex to NFT Studio and compare the SDK, Studio and
Wallet using a simulated chip and REST node. They require neither a physical
reader nor a Tokenomy checkout.

## Recover an unsigned handoff

The [ROM command planner](rom/cli.rs) selects supported options, prepares metadata
and collection fields and checks proof handoffs before writing files. The SDK and
NFT Studio share [reader decisions](rom/reader.rs) for deployment pins, NTAG manifests,
the immutable identity across chip exchanges and transaction results. A fresh
ownership query can return a new owner after a transfer. File handling, REST,
proof encoding and signature verification stay in the local adapters.

ROM decisions run in memory by default. To detect conflicting retries across
runs, create a private directory and pass `--rom-db data/issuance.sqlite` to
`mint-request`, `mint-message`, `action-request`, `action-message` and
`transaction`. Use a separate output path. Keep the same database for the
whole operation. The SQLite files are unencrypted.

The [journal](sdk/journal.ts) stores request and unsigned output digests in
`nft-handoffs` and one confirmed height per chain and transaction hash in
`nft-observations`. It excludes private keys and proof bytes.
If file output fails after commit, repeat
the identical command with a fresh output path and the original proof. A different
unsigned result for that request fails. Verify the journal and node before retrying
a conflict. Each transaction check still contacts the selected REST node. An
observation grants no ownership or signing rights.

## Prepare an item

Try the metadata command with the included icon. It accepts a PNG, JPEG or WebP
of up to 1 MiB. Choose a new output directory for each run.

```sh
mkdir -p -m 700 data
npm run nft -- metadata \
  --image docs/assets/secure-element.png \
  --name "IPI Object #1" \
  --description "A sample item for local verification." \
  --out data/item-1
```

Inspect `data/item-1/manifest.json` for the image and metadata hashes, IPFS
URIs and `published: false`. The CLI writes an image copy and `metadata.json`
locally. For a real item, [publish and pin the exact bytes as CIDv1 raw blocks](docs/DEPLOYMENT.md#3-publish-the-item-metadata)
before locking a chip. Wrapping the files in UnixFS changes the identifiers.

1. Choose the collection, unused token ID, metadata URI, metadata hash and initial owner.
2. Build the [mint request](docs/DEPLOYMENT.md#4-prepare-the-chip-binding-and-mint-request).
   The chip proof binds the network, collection, ID, URI, hash, issuer and initial owner.
3. Provision the chip and verify its permanent binding. Use `mint-message` to
   normalize the signature and generate the unsigned contract message.
4. The authorized minter [signs and broadcasts through the native IPI CLI](docs/DEPLOYMENT.md#5-mint-and-confirm).
   Check the indexed transaction and read back the issuance before releasing the item.

Never enter an account seed or a chip private key into this CLI. **Do not send
funds to the collection.** Contract executions reject attached funds and there
is no withdrawal method for direct bank deposits. Pay chain gas separately.

## Choose a deployment

Version `0.2.0` implements `ipi-nft-chip-v2`. Use the
[NTAG X DNA profile](protocol/ntag-x-dna-v2.json) for the approved Wasm checksum.
The [finance-network deployment record](deployments/ipi-r1-finance-37905100-1.release.md)
documents the collection verified on 23 November 2026. The
[historical testnet release](deployments/ipi-testnet-1.release.md) uses the v1
Java Card protocol. Always verify the target deployment before use.

[NFT Studio deployment](docs/DEPLOYMENT.md#hand-off-to-nft-studio) uses
`pokedex-deployment` to check the chain, collection, code ID, actual Wasm,
protocol, version, absence of an upgrade administrator and expected minter.
`verify-deployment` rechecks versioned profiles and the pinned minter. Keep
code IDs as decimal strings and distribute the verified record through a trusted channel.

## Built for IPI secure elements

<p align="center">
  <img src="docs/assets/secure-element.png" alt="IPI secure element — a blue chip carrying the IPI emblem" width="160" />
  <br />
  <strong>Open source on-chain. A private key inside your object.</strong>
</p>

```mermaid
flowchart LR
    F[NFT Pokédex] -->|Prepare chip| A[Physical item / secure chip]
    A -->|Public key + signed mint proof| B[NFT Studio]
    B -->|Unsigned mint| I[Issuer]
    I -->|Authorized mint transaction| C[CW721 collection on IPI]
    D[Reader] -->|Fresh random challenge| A
    A -->|Signature| D
    C -->|Public key, binding, status and owner| D
    E[IPFS / HTTPS] -->|Hash-verified metadata| D
```

The hardware profile requires on-chip generation of a non-exportable NIST P-256
(secp256r1) key and permanent binding to one NFT. The chip must prevent import,
reset, rebinding and unrestricted signing. Account keys may independently use
secp256k1 or secp256r1. Keep management credentials separate from both.

## Integrate a reader

Supply `verifiedDeployment` with `chainId`, `rest`, `collection`, `codeId` and
`wasmSha256`. Implement `card.prove` in your transport to compare the requested
binding with the locked one and honor the abort signal.

```ts
import { IpiNftClient, compactSignature } from "./dist/sdk/index.js";

const client = new IpiNftClient(verifiedDeployment);
const token = await client.authenticateChip("item-1", async ({ nonce, bindingHash, signal }) => {
  // The card adapter checks the stored binding and obtains a signature over
  // IPI_NFT_PROOF_V2 followed by one zero byte, the stored binding, and the nonce.
  const der = await card.prove({ nonce, bindingHash, signal });
  return compactSignature(der, "der");
});

console.log(token.owner); // Owner observed on IPI after authentication
```

The SDK gives each 32-byte random challenge one attempt and a default lifetime
of 30 seconds. After verification it checks the deployment and issuance again,
including burn state, key, binding, issuer and initial owner. It returns the
owner observed on that second read. The REST node is trusted for chain state.

The [wire protocol](docs/CHIP-PROTOCOL.md) hashes the proof message once with
SHA-256. A hashing card API takes the full `proofMessage(bindingHash, nonce)`.
A prehashed API takes its digest. Contract JSON carries compressed public keys
and low-S compact signatures in base64, and hashes and nonces in hex.

## Contract interface

| Operation | Rules enforced by the [v2 contract](schema/ipi-nft.json) |
| --- | --- |
| `mint`, `update_minter_ownership` | The current minter issues tokens. A new minter must accept the handover. |
| `transfer_nft`, `send_nft`, `burn` | The current owner signs the transaction. The chip signs a separate action with the current sequence and an expiry at most 1,000 blocks ahead. The expiry block itself is excluded. |
| CW721 queries and approvals | Standard ownership, enumeration and approval queries remain available. Approvals cannot replace either required signature. |
| `protocol`, `issuance`, `token_by_chip` | The chip key and metadata commitment stay fixed. A burned token leaves a permanent record, reserving its ID and key within the collection. |
| `verify_chip` | Checks signature validity. The calling reader must enforce challenge freshness and single use. |

## Development and releases

Read [AGENTS.md](AGENTS.md), [CONTRIBUTING.md](CONTRIBUTING.md) and the
[OpenSpec guide](openspec/README.md). Run `npm run check:specs` for the
[current specs](openspec/specs/) and archived changes. The [shared vectors](protocol/vectors.json) contain
a public test key. Keep it out of production.

Contract builds need Docker with `linux/amd64` support or emulation. The
[toolchain lock](toolchain.lock.json) pins Rust 1.86.0 and the optimizer
for Wasm. The local ROM host has its own toolchain as described in [Quick start](#quick-start).
The first build downloads dependencies.

```sh
npm run test:contract
npm run schema
npm run build:contract
npm run test:release
```

Review generated [schema changes](schema/). The build executes the optimized
Wasm in [CosmWasm VM](tools/wasm-tests/) through mint, verification, transfer,
burn and rejected reissue. After success, `artifacts/` contains `ipi_nft.wasm`,
`checksums.txt` and `release.json`. Verify the manifest’s source hashes, Git
revision and clean working tree before distribution. The release test compares
the artifact to the pinned v2 checksum and checks the `pokedex-deployment` export.

Use `npm run test:preview` and `npm run schema:preview` only for the separate
[typed issuance lookup preview](previews/issuance-lookup/README.md). Its Wasm
and schemas belong to a future collection.

## Infinite security. Uniquely yours.

<p align="center">
  <img src="docs/assets/secure-element-dog.png" alt="IPI security guardian — a fierce dog in a neon-lit server room wearing an IPI secure element" width="560" />
</p>

“Infinite security” is an ambition. A fresh proof establishes control of a key.
Hardware provenance requires trusted provisioning. A genuine chip can still be
relayed remotely or moved to another enclosure. On-chain ownership is separate
from physical delivery and legal title. Reader proofs cannot authorize an
ownership change or a payment. There is no key replacement or recovery route.
Read the [security model](SECURITY.md) before choosing a chip or reader.

## License and provenance

Copyright (c) 2026 IPI contributors. IPI NFT uses the
[GNU Affero General Public License, version 3 only](LICENSE) (`AGPL-3.0-only`).
The [official GNU text](https://www.gnu.org/licenses/agpl-3.0.txt),
[previous MIT notice](docs/history/MIT-LICENSE.txt), [Stargaze attribution](UPSTREAM.md)
and [historical release notes](docs/history/) document the project’s origins.
CW721 uses [public-awesome/cw-nfts](https://github.com/public-awesome/cw-nfts).
Dependencies and generated OpenSpec skills retain their own licenses.
