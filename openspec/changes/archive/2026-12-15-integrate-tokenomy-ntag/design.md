# Design

## Context

Tokenomy requires SIGMA-I, FULL and VCOM. An existing public NFC station uses PC/SC, its own sealed record and separate enrollment credentials.

## Goals / Non-Goals

Reuse the original authenticated signer and verifier on the NFT side. Leave wallet intents, account permissions, Java Card v1, consensus and the deployment ABI unchanged. Keep deployment and hardware qualification outside the change.

## Decisions

Pin selected original files with hashes and compare against upstream Git in integration tests. Extend the native client locally with a purpose-specific operation so NFT requests cannot enter the payment API. Preserve the existing PC/SC transport. Its signatures pass through the same Tokenomy normalization and verification code. Using the authenticated signer for a plain NFC command would require violating its session requirements.

## Risks / Trade-offs

The separate native tool adds a build dependency. Test against shared vectors, malformed inputs and a synthetic transport. These checks cover message compatibility and failure handling. They cannot establish hardware identity, access policy, field reliability or proximity.
