# Design

## Context

The CLI verifies chip proofs through the TypeScript SDK and queries a configured REST node. It emits unsigned UTF-8 JSON. ROM runs as a separate local host.

## Goals / Non-Goals

Preserve exact message bytes, input limits and refusal to overwrite files. Store hashes instead of proof material and callbacks. Keep deployment authorization and signing outside this host.

## Decisions

Use SHA-256 of the protocol request bytes for stable handoff identity. A ROM action attaches the verified output digest once. Repeating the original create and action uses the original revision and keys. Existing requests can be imported at message generation after all checks. A separate immutable Resource records positive uint64 heights as decimal text. Journal identities include the chain. Retain the CLI's stateless operation with an in-memory ROM store by default. Allow an explicit persistent database for restart checks.

## Risks / Trade-offs

A file write may fail after commit. Replay the same message to a fresh path. A changed proof for an existing handoff requires investigation. A local record cannot authenticate a node or prove on-chain execution. Loopback and fixture tests check replay and rejection, without hardware or network qualification.

## Migration Plan

Build the sibling ROM host and install the Node adapter. Existing request files remain valid. Preserve the journal on rollback. No contract, SDK wire or ABI migration is required.
