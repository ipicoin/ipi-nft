# NXP NTAG X DNA for IPI NFT

The [source manifest](tokenomy.lock.json) identifies 19 files from
`ipi-tokenomy` at commit `f5272f87fbc2b15c3c08ca44231e2274c767078a`, under
`lab/r1_native`. The C signer, session worker, build recipes, Go client,
credential handling and proof code retain their original bytes. This
standalone Go module keeps the upstream import path for those files.
The dependency list is reduced to the packages in this directory.

NFT-specific code lives in [the proof command](cmd/ntag-proof/main.go)
and [the reader](device/nxpclient/nft.go). Both build from local sources.
`build.py --check` compares the imported files with the pinned manifest.
The full integration workspace suite additionally checks the original
Tokenomy Git objects. Keep the approved source hashes, build script
and lockfiles in NFT Pokédex and NFT Studio in sync when importing another reviewed revision.

## Build and test

Use Linux, Python 3.10+ and Go 1.26. Run from `native/ntag`. The first
Go build may download the modules identified by `go.sum`.

```sh
python3 -I -S build.py --check
python3 -I -S test_build.py
mkdir -p dist
python3 -I -S build.py --proof dist/ntag-proof
go test -mod=readonly ./...
go vet -mod=readonly ./...
```

The build script verifies the manifest and imported bytes before staging
them in a private directory. The [build tests](test_build.py) cover
missing, altered and linked inputs. The [proof tests](cmd/ntag-proof/main_test.go)
exercise the shared NFT v2 vectors and the six archived Tokenomy run-08
signatures from two software accounts.

For an offline check of the SDK, Wallet and both NFT applications, follow the
[ROM setup](../../README.md#quick-start) and run `npm run verify:rom` in
the sibling integration repository. This suite simulates the chip and REST
node. The [reader](../../sdk/client.ts) checks the deployment before the
exchange and [ROM](../../rom/reader.rs) compares immutable identity on
the second read. A changed owner can be returned after a transfer. A burn
or changed binding fails authentication. Use the Go tests above to check
the native proof frame independently.

## NFC and PC/SC

NFT Pokédex and NFT Studio run `ntag-proof` locally after an object signs
an NFT v2 message. The verifier reads a single frame on standard input, through EOF.

| Field | Bytes |
| --- | --- |
| Public key length | 1 |
| SEC1 P-256 key | 33 or 65 |
| Device signature | 64, unsigned big-endian R followed by S |
| NFT preimage | 81 for proof, or a bounded station transfer or burn message |

The tool passes the complete preimage to Tokenomy's `VerifySignature`,
which hashes it once. It returns 64 canonical low-S bytes on success.
Invalid input produces an empty result and a nonzero exit status.
If NFT Pokédex loses the response during key generation, length zero omits
the unknown key. That mode normalizes candidate proof signatures without
authenticating them. NFT Pokédex must recover one consistent public key from
two distinct challenges and confirm it against the chip before releasing the
writer handoff. NFT Studio uses the existing key.

## Authenticated VCOM reader for evaluation

The [C signer](device/nxp/raw-signer.c) requires a real SIGMA-I verifier
session with FULL communication. Use a clean NXP nxmw Git checkout at
`c167a961236e3d3056407723ef81b1f86b40b8cc`. This example uses Debian
amd64 paths, CMake 3.30.5, OpenSSL 3 and Node.js. The output directory
must be new. The build performs a host link check and a synthetic transport
test before producing `worker/session-worker`. It opens no device.

```sh
export IPI_NXP_CC=/usr/bin/gcc IPI_NXP_CXX=/usr/bin/g++
export IPI_NXP_CMAKE=/usr/bin/cmake IPI_NXP_MAKE=/usr/bin/make
export IPI_NXP_OPENSSL_INCLUDE=/usr/include
export IPI_NXP_OPENSSL_CRYPTO=/usr/lib/x86_64-linux-gnu/libcrypto.so.3
export IPI_NXP_OPENSSL_SSL=/usr/lib/x86_64-linux-gnu/libssl.so.3
python3 -I -S build.py --worker /path/to/nxmw "$PWD/dist/evaluation"
```

Use the Go library from a trusted host application. Supply an approved
worker path and digest, operator-selected VCOM reader, protected credential
directory, explicit evaluation credentials and root pins, trusted clock,
timeout of at most 12 seconds and slot 4 in `nxpclient.Config`. Keep that
configuration immutable. Check the expected deployment, active object
and sealed binding before the exchange. Use the compressed key from
that object and a fresh 32-byte nonce. Propagate cancellation through
the context and discard the challenge on every outcome.

```go
reader, err := nxpclient.NewNFTReader(cfg, compressedKey, bindingHash)
if err != nil {
    return nil, err
}
return reader.SignProof(ctx, nonce)
```

The operation builds the NFT v2 proof preimage internally. The original
one-shot client sends its SHA-256 digest and checks the response with the
configured key. Recheck the chain and expiry before accepting a proof.
Never retry an uncertain operation automatically. The C worker is a
low-level evaluation component. Keep it private to the trusted caller.
Each PC/SC application ships just the proof verifier and its NFC adapter.

[Simulated worker tests](device/nxpclient/nft_test.go) cover the frame,
cancellation, one-attempt behavior, credential expiry and invalid responses.
Software results establish neither physical device identity nor qualification
of silicon, provisioning or transport. See the [security model](../../SECURITY.md).
