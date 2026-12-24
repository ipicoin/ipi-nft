## Context

The physical NFT contract requires an additional proof. Ordinary wallets expect standard CW721 execution and ownership queries.

## Goals / Non-Goals

Support digital title, transfer and fixed price purchase. Existing chip bindings, funds in other contracts, generic swaps and cross-chain migration remain independent.

## Decisions

Use a separate no-admin code and address. The native bank pays the seller directly in the same transaction. Each listing gets a monotonically increasing ID to prevent accidental acceptance of a replacement offer. Retain the token ID on burn and update the ownership index with every movement. Emit an ordinary receiver callback and require transaction rollback on failure.

## Risks / Trade-offs

An approved operator can transfer items. Holders must grant permissions carefully. A direct bank deposit cannot be recovered. An immutable URI cannot guarantee availability. Validate native balances and rollback, then test optimized Wasm separately. A verified chain and an operator transaction are needed for a live deployment.
