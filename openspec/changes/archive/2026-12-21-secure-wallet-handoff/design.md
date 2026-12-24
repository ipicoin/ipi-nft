## Context

The deployed v2 bytecode and the address form part of the trust model for existing cards. A new chain needs a separate deployment.

## Goals / Non-Goals

Make signing inputs explicit and cover ownership boundaries in tests. Preserve the existing contract ABI and historical chip vectors.

## Decisions

Check recipient addresses in message preparation so existing collections benefit without changing their binding. Require the caller to choose a network instead of guessing it from the issuer. Verify authorized actions at adjacent heights using independently signed messages.

## Risks / Trade-offs

A 32-byte address alone cannot prove callback support. Operators must rehearse deposit and release with a known receiver. SDK checks cannot constrain custom transactions sent directly to older code.
