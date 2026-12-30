# IPI Objects v2 on the finance network

The immutable v2 collection was deployed on 23 November 2026 to the live `ipi-r1-finance-37905100-1` network through `ipi-validator-shadowblade`. The deployed Wasm matches the Tokenomy and Pokédex NTAG X DNA checksum. The deployment identity and confirmed transaction hashes are recorded in the companion file. [Deployment record](ipi-r1-finance-37905100-1.json)

| Operation | Height | Gas used | Gas limit | Fee in IPI |
| --- | --- | --- | --- | --- |
| Store code 1 | 1380603 | 5599450 | 5900000 | 0.0059 |
| Instantiate | 1380618 | 206700 | 1000000 | 0.001 |

The existing `operator` account is the collection minter. Its balance after deployment was 0.9911 IPI. Both transactions returned execution code zero. The collection reported zero issued NFTs at handoff.

## Current workstation and issuer workflow

1. For a blank NTAG X DNA, the factory operator runs
   `/work/ipi/start-nft-pokedex.sh` offline and gives the customer the
   prepared chip and its private `ipi-nft-ready/v1` handoff. Keep factory
   credentials at the factory. An already prepared chip skips this step.
2. An authorized operator starts `/work/ipi/start-nft-studio.sh --finance`
   for this network. Check the displayed chain and collection against the
   [record](ipi-r1-finance-37905100-1.json) and verify the current issuer.
   Stop on any mismatch. The deployment-day checks below are historical.
3. In Studio select **Write NFT** and **Open chip handoff**. Confirm that
   the chip matches, enter the initial owner and token ID, then prepare and
   publish the metadata. **Write NFT to card** permanently locks the record.
   After an interruption resume the same job with the same chip and handoff.
4. Send only the public `mint.json` and matching public `manifest.json`
   from this Studio job to the issuer via a trusted channel. Keep the
   handoff, keys and working directory private.
5. The issuer checks the deployment, token, owner, chip and metadata
   against the approved job before signing with the native account keyring.
   Follow the [deployment and submission procedure](../docs/DEPLOYMENT.md).
   Record the transaction hash and check inclusion and execution before
   considering any retry.
6. In Studio use **Verify blockchain mint** with the same chip present.

## Service configuration and verification on 23 November 2026

The release and SDK were installed at `/opt/ipi-nft/current`. Node.js 24.22.2 is isolated under `/opt/ipi-nft/runtime`. The REST API is enabled on `ipi-validator-shadowblade2` and published on server loopback `127.0.0.1:1317`. Its systemd override is `95-nft-rest.conf`, with prior configuration backed up under `/opt/ipi-nft/backups/2026-11-23`. The secondary validator resumed synchronized operation after its restart.

Both the server SDK and the workstation Pokédex verified chain identity, code ID, actual Wasm bytes, protocol, version, absent administrator and minter. The missing-token REST response matched the station's preparation checks. Kubo and PC/SC were available. The physical write and first mint were pending at handoff.
