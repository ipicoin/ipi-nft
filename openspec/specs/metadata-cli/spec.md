# metadata-cli Specification

## Purpose
Define deterministic content preparation and local transaction-message tooling without custody of account or chip private keys.

The [CLI](../../../sdk/cli.ts) calls the [ROM planner](../../../rom/cli.rs) and
[SDK codecs](../../../sdk/core.ts). The [journal adapter](../../../sdk/journal.ts)
uses [handoff and observation records](../../../rom/mod.rs) when a database is selected.
[Core tests](../../../tests/core.test.ts) check exact bytes. [CLI tests](../../../tests/cli.test.ts)
cover a missing host, restart, conflicting outputs and transaction heights.
See the [operator guide](../../../docs/DEPLOYMENT.md) for issuance steps.

## Requirements

### Requirement: Metadata commits to exact content bytes
Metadata preparation SHALL accept PNG, JPEG or WebP headers with image bytes bounded to 1 MiB. It SHALL create deterministic UTF-8 JSON ending in one newline, include the image hash and MIME type, and derive CIDv1 raw-block IPFS URIs from exact image and metadata bytes.

#### Scenario: Identical inputs are prepared twice
- **WHEN** the same supported image, name, description and ordered attributes are supplied
- **THEN** metadata bytes, hashes and generated content URIs are identical

#### Scenario: Metadata bytes change after preparation
- **WHEN** even a whitespace or newline change alters the committed metadata bytes
- **THEN** verification against the original SHA-256 fails

### Requirement: Local verification is bounded and does not publish content
Metadata verification SHALL bound input to 64 KiB, validate the expected SHA-256 and decode valid UTF-8 JSON only after the hash matches. Preparation SHALL identify outputs as unpublished. These operations MUST NOT automatically publish, pin or execute referenced content.

#### Scenario: Metadata is prepared offline
- **WHEN** the metadata command succeeds
- **THEN** it writes an image copy, metadata and hash manifest with `published: false` and performs no upload

### Requirement: Transaction tooling prepares unsigned messages
The CLI SHALL prepare collection, mint, transfer, send and burn JSON without accepting account seeds or production chip private keys. It MUST NOT sign or broadcast transactions. Mint and ownership-action preparation SHALL recheck request commitments and verify the supplied chip proof before emitting chain JSON. Ownership actions SHALL include sequence and expiry as uint64 strings.

#### Scenario: Mint request has been edited
- **WHEN** a saved request's binding hash, nonce or proof message differs from its recomputed value
- **THEN** mint-message generation fails

#### Scenario: Broadcasting or unknown flags are requested
- **WHEN** a user supplies an unsupported command or option
- **THEN** the CLI reports an error instead of pretending to submit a transaction

#### Scenario: Action request has been edited
- **WHEN** owner, target, callback, sequence or expiry differs from the signed action
- **THEN** action-message generation fails

### Requirement: Generated files are protected from accidental replacement
The CLI SHALL create output files exclusively and SHALL fail when an output file or metadata output directory already exists. New data files SHALL request mode `0600` and metadata directories mode `0700` on systems supporting those permissions. Input files MUST be regular files within command-specific limits.

#### Scenario: Existing output path is reused
- **WHEN** a command targets an existing generated file or directory
- **THEN** it fails without overwriting the existing content

### Requirement: Transaction confirmation requires committed successful execution
Transaction verification SHALL check the expected chain and exact transaction hash, require a positive committed uint64 height and accept only execution code zero. Mempool acceptance, missing results and failed execution MUST NOT be reported as a confirmed successful transaction.

#### Scenario: Broadcast was accepted but no committed result exists
- **WHEN** verification cannot retrieve a matching successful transaction at a positive height
- **THEN** the CLI does not report successful confirmation

### Requirement: Export a verified deployment for the Pokédex NTAG profile

The `pokedex-deployment` CLI command SHALL export a versioned NTAG manifest for NFT Studio containing the chain ID, trusted REST URL, collection address, decimal code ID, approved Wasm SHA-256, profile, protocol, contract version and verified minter. Before writing it, the CLI SHALL verify the NTAG-compatible chain ID, deployment, no-admin policy, Tokenomy v2 artifact and expected minter through the configured node.

#### Scenario: The intended NTAG collection is live

- **WHEN** the selected immutable collection reports the expected issuer, contract version and proof protocol and its downloaded Wasm matches the approved NTAG pin
- **THEN** the CLI writes a versioned manifest retaining the original five deployment fields that NFT Studio can load

#### Scenario: The collection or node does not match

- **WHEN** the chain ID, artifact, deployment or minter differs or verification fails
- **THEN** the CLI fails before creating the output file

### Requirement: Action files carry the complete supported callback payload

The action CLI SHALL accept callback bytes up to the SDK limit of 65,536 bytes and SHALL reject oversized payloads and oversized input files.

#### Scenario: Maximum callback payload

- **WHEN** an otherwise valid send request supplies a 65,536-byte callback as hex
- **THEN** the CLI can prepare the unsigned action message

### Requirement: Recheck the exported NTAG deployment

The CLI SHALL validate the complete NTAG profile, chain ID and minter address on reading a deployment with a profile or schema version. The `verify-deployment` command SHALL compare a recorded minter to the current minter. Five-field deployment files SHALL remain usable.

#### Scenario: An exported manifest is incomplete or inconsistent
- **WHEN** a versioned manifest lacks the recorded minter or contradicts the approved profile
- **THEN** the CLI refuses to use it

#### Scenario: A collection changes minter
- **WHEN** the current minter differs from the one in the manifest
- **THEN** deployment verification fails
- **AND** token lookup remains independent of the current minter

### Requirement: Choose the network and NFT destination explicitly

The collection CLI SHALL require a chain ID. Before constructing a mint request, mint message or owner action, the CLI and SDK SHALL reject the NFT collection itself as the initial owner or recipient. A send callback SHALL require an IPI contract-format receiver.

#### Scenario: An operator omits the network
- **WHEN** collection-message has no chain ID
- **THEN** it fails without selecting a legacy network or writing a file

#### Scenario: The target would strand the item
- **WHEN** a caller supplies the NFT collection itself as owner, transfer recipient or callback receiver, or a 20-byte account as a callback receiver
- **THEN** the tool refuses the request before emitting a message

#### Scenario: A wallet transfers to another account
- **WHEN** the current owner and chip authorize a transfer to a different IPI account
- **THEN** the unsigned message preserves the signed recipient, sequence and expiry

### Requirement: Recover an exact unsigned handoff

The CLI SHALL record the proof request digest and bind at most one unsigned output digest to that request within a selected journal. Recovery SHALL still verify the input and proof. Evidence lives in `sdk/cli.ts`, `rom/mod.rs` and `tests/cli.test.ts`.

#### Scenario: An operator repeats a handoff after restart
- **WHEN** the same valid request and proof target a different unused output file
- **THEN** the CLI writes identical unsigned content
- **AND** a conflicting unsigned result for the same request fails before output

### Requirement: Detect conflicting transaction observations

After the existing node checks, the CLI SHALL accept one successful transaction height per chain and hash in a selected journal. Repeated verification SHALL query the node again.

#### Scenario: A trusted node reports another height
- **WHEN** the node now places the same transaction on the same chain at a different height
- **THEN** the CLI refuses confirmation and retains the original height

### Requirement: ROM command planning
The CLI in `sdk/cli.ts` SHALL obtain an unsigned command plan from local ROM even without a journal and require a successful matching transaction before recording a height. See `rom/` and `tests/cli.test.ts`.

#### Scenario: Invalid invocation
- **WHEN** the caller supplies an unknown operation or an unsupported option
- **THEN** processing stops before any file output or node request.
