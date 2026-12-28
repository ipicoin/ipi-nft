# Design

## Context

The trusted-node reader and unsigned CLI share the same host as the local issuer. The reader retains local challenge lifetime and single-use enforcement.

## Goals / Non-Goals

Centralize application decisions without changing wire formats, proof verification, account signing or the CosmWasm ABI.

## Decisions

Use typed ROM actions over projected evidence. The host can return a plan or refusal before the adapter starts the next external operation. A second TypeScript policy would drift between entry points. Transient decisions run in memory so their inputs never enter a durable event log. Existing persistent resources keep their schemas.

## Risks / Trade-offs

The local binary must match the application and incurs process startup cost. Fail closed if unavailable. Exercise decisions through offline caller tests and strict specifications. Fixtures cannot attest a physical chip, authenticate a REST node or confirm a deployment.
