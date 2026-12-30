# Design

## Context

The collection operator exports a verified deployment. The factory supplies a prepared chip and a private writer credential.

## Goals / Non-Goals

Route the two files to NFT Studio and keep account signing with the issuer. Leave Rust, SDK, CLI, ABI and pinned artifacts unchanged.

## Decisions

Retain the existing `pokedex-deployment` command for scripts and document its current consumer. Describe chip preparation separately from writing and public verification.

## Risks / Trade-offs

The historical command name can obscure file ownership. Label the public and private inputs explicitly. Compare instructions with both applications, check links and run strict OpenSpec validation. These checks cover documentation only. They cannot qualify a chip or verify a live mint.
